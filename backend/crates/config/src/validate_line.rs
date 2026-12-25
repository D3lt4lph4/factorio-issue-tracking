mod validate_step;
mod validate_storage;

use factory_domain::line::{
    ColumnFlow, Exit, Line, LineDestination, LineOnly, ParkedTank, Shipping,
};
use factory_domain::step::Step;

use crate::error::ConfigError;
use crate::factory_file::LineFile;
use crate::validate_line::validate_step::validate_step;
use crate::validate_line::validate_storage::validate_storage;

/// Validates everything about one line that can be checked without looking at the other lines.
/// The first fault found is the one reported.
pub fn validate_line(line_key: &str, line_file: &LineFile) -> Result<Line, ConfigError> {
    let steps = validated_steps(line_key, line_file)?;
    let storage = line_file
        .storage
        .as_ref()
        .map(|storage_file| validate_storage(line_key, storage_file))
        .transpose()?;
    let destination = validated_destination(line_key, line_file)?;
    let category = validated_category(line_key, line_file)?;
    let ships_by = validated_shipping(line_key, line_file)?;
    let flows = validated_flow(line_key, line_file, ships_by)?;
    refuse_train_line_with_exits(line_key, line_file, ships_by)?;
    Ok(Line {
        key: line_key.to_string(),
        name: line_file.name.clone(),
        steps,
        exits: exits(line_file),
        storage,
        category,
        only: line_only(line_file),
        ships_by,
        group: line_file.group.clone(),
        flows,
        parked: parked_tanks(line_file),
        destination,
    })
}

fn validated_steps(line_key: &str, line_file: &LineFile) -> Result<Vec<Step>, ConfigError> {
    if line_file.steps.is_empty() {
        return Err(ConfigError::LineWithoutSteps {
            line_key: line_key.to_string(),
        });
    }
    line_file
        .steps
        .iter()
        .map(|step_file| validate_step(line_key, step_file))
        .collect()
}

fn validated_destination(
    line_key: &str,
    line_file: &LineFile,
) -> Result<LineDestination, ConfigError> {
    let keys_given = match (&line_file.feeds, &line_file.ends_at) {
        (Some(target_line_key), None) => {
            return Ok(LineDestination::Feeds {
                line: target_line_key.clone(),
            });
        }
        (None, Some(state)) => {
            return Ok(LineDestination::EndsAt {
                state: state.clone(),
            });
        }
        (Some(_), Some(_)) => "both",
        (None, None) => "neither",
    };
    Err(ConfigError::LineDestination {
        line_key: line_key.to_string(),
        keys_given,
    })
}

fn validated_category(line_key: &str, line_file: &LineFile) -> Result<Option<String>, ConfigError> {
    let category = line_file.category.clone();
    if category
        .as_ref()
        .is_some_and(|category| category.trim().is_empty())
    {
        return Err(ConfigError::CategoryEmpty {
            line_key: line_key.to_string(),
        });
    }
    Ok(category)
}

fn validated_shipping(line_key: &str, line_file: &LineFile) -> Result<Shipping, ConfigError> {
    match line_file.ships_by.as_deref() {
        None | Some("rocket") => Ok(Shipping::Rocket),
        Some("train") => Ok(Shipping::Train),
        Some(unknown_shipping) => Err(ConfigError::UnknownShipping {
            line_key: line_key.to_string(),
            shipping: unknown_shipping.to_string(),
        }),
    }
}

/// Only a line shipping by train is a column, so only such a line may say which way it flows.
fn validated_flow(
    line_key: &str,
    line_file: &LineFile,
    ships_by: Shipping,
) -> Result<ColumnFlow, ConfigError> {
    let flows = match line_file.flows.as_deref() {
        None | Some("down") => ColumnFlow::Down,
        Some("up") => ColumnFlow::Up,
        Some(unknown_flow) => {
            return Err(ConfigError::UnknownFlow {
                line_key: line_key.to_string(),
                flow: unknown_flow.to_string(),
            });
        }
    };
    if line_file.flows.is_some() && ships_by != Shipping::Train {
        return Err(ConfigError::FlowsWithoutTrain {
            line_key: line_key.to_string(),
        });
    }
    Ok(flows)
}

/// A line shipping by train is drawn as a column, which has no place for exit chests.
fn refuse_train_line_with_exits(
    line_key: &str,
    line_file: &LineFile,
    ships_by: Shipping,
) -> Result<(), ConfigError> {
    if ships_by == Shipping::Train && !line_file.exits.is_empty() {
        return Err(ConfigError::TrainLineWithExits {
            line_key: line_key.to_string(),
        });
    }
    Ok(())
}

fn exits(line_file: &LineFile) -> Vec<Exit> {
    line_file
        .exits
        .iter()
        .map(|exit_file| Exit {
            name: exit_file.name.clone(),
            label: exit_file.label.clone(),
        })
        .collect()
}

fn line_only(line_file: &LineFile) -> Option<LineOnly> {
    line_file.only.as_ref().map(|line_only_file| LineOnly {
        client: line_only_file.client.clone(),
        by_email: line_only_file.by_email,
        no_other_category: line_only_file.no_other_category,
    })
}

fn parked_tanks(line_file: &LineFile) -> Vec<ParkedTank> {
    line_file
        .parked
        .iter()
        .map(|parked_tank_file| ParkedTank {
            name: parked_tank_file.name.clone(),
            label: parked_tank_file.label.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_domain::step::StepRequirement;

    use crate::factory_file::{ExitFile, StepFile, StorageFile};

    fn step(places: u32, expected_days: f64, requires: &[&str]) -> StepFile {
        StepFile {
            name: "Doing".to_string(),
            label: "dev::doing".to_string(),
            places,
            expected_days,
            requires: requires.iter().map(|value| value.to_string()).collect(),
        }
    }

    fn line(steps: Vec<StepFile>, feeds: Option<&str>, ends_at: Option<&str>) -> LineFile {
        LineFile {
            name: "Development".to_string(),
            category: None,
            only: None,
            group: None,
            flows: None,
            parked: vec![],
            ships_by: None,
            steps,
            exits: vec![],
            storage: None,
            feeds: feeds.map(str::to_string),
            ends_at: ends_at.map(str::to_string),
        }
    }

    #[test]
    fn line_without_steps_is_rejected() {
        let error =
            validate_line("development", &line(vec![], None, Some("released"))).unwrap_err();
        assert!(matches!(error, ConfigError::LineWithoutSteps { .. }));
        assert!(error.to_string().contains("`development`"));
    }

    #[test]
    fn zero_places_is_rejected() {
        let error = validate_line(
            "development",
            &line(vec![step(0, 1.0, &[])], None, Some("released")),
        )
        .unwrap_err();
        assert!(matches!(error, ConfigError::PlacesBelowOne { .. }));
        assert!(error.to_string().contains("`Doing` of line `development`"));
    }

    #[test]
    fn zero_expected_days_is_rejected() {
        let error = validate_line(
            "development",
            &line(vec![step(1, 0.0, &[])], None, Some("released")),
        )
        .unwrap_err();
        assert!(matches!(error, ConfigError::ExpectedDaysNotPositive { .. }));
    }

    #[test]
    fn unknown_requirement_is_rejected() {
        let error = validate_line(
            "development",
            &line(vec![step(1, 1.0, &["coffee"])], None, Some("released")),
        )
        .unwrap_err();
        assert!(matches!(error, ConfigError::UnknownRequirement { .. }));
    }

    #[test]
    fn known_requirements_are_accepted() {
        let line = validate_line(
            "development",
            &line(
                vec![step(1, 1.0, &["merge_request", "reviewer"])],
                None,
                Some("released"),
            ),
        )
        .unwrap();
        assert_eq!(
            line.steps[0].requires,
            vec![StepRequirement::MergeRequest, StepRequirement::Reviewer]
        );
    }

    #[test]
    fn a_category_is_kept_and_a_line_without_one_has_none() {
        let mut line_file = line(vec![step(1, 1.0, &[])], None, Some("released"));
        assert_eq!(
            validate_line("development", &line_file).unwrap().category,
            None
        );
        line_file.category = Some("cat::dev".to_string());
        assert_eq!(
            validate_line("development", &line_file).unwrap().category,
            Some("cat::dev".to_string())
        );
    }

    #[test]
    fn an_empty_category_is_rejected() {
        let mut line_file = line(vec![step(1, 1.0, &[])], None, Some("released"));
        line_file.category = Some(" ".to_string());
        let error = validate_line("development", &line_file).unwrap_err();
        assert!(matches!(error, ConfigError::CategoryEmpty { .. }));
        assert!(error.to_string().contains("`development`"));
    }

    #[test]
    fn line_with_both_feeds_and_ends_at_is_rejected() {
        let error = validate_line(
            "development",
            &line(vec![step(1, 1.0, &[])], Some("other"), Some("released")),
        )
        .unwrap_err();
        assert!(error.to_string().contains("but has both"));
    }

    #[test]
    fn line_with_neither_feeds_nor_ends_at_is_rejected() {
        let error =
            validate_line("development", &line(vec![step(1, 1.0, &[])], None, None)).unwrap_err();
        assert!(error.to_string().contains("but has neither"));
    }

    /// Everything that can be wrong with one line, in the order it is looked for.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum LineFault {
        NoStep,
        NoPlace,
        NoExpectedDays,
        UnknownRequirement,
        StorageWithoutName,
        StorageWithoutCapacity,
        EmptyPriorityPrefix,
        TwoDestinations,
        NoDestination,
        EmptyCategory,
        UnknownShipping,
        UnknownFlow,
        FlowWithoutTrain,
        TrainWithExits,
    }

    const LINE_FAULTS_IN_ORDER: [LineFault; 14] = [
        LineFault::NoStep,
        LineFault::NoPlace,
        LineFault::NoExpectedDays,
        LineFault::UnknownRequirement,
        LineFault::StorageWithoutName,
        LineFault::StorageWithoutCapacity,
        LineFault::EmptyPriorityPrefix,
        LineFault::TwoDestinations,
        LineFault::NoDestination,
        LineFault::EmptyCategory,
        LineFault::UnknownShipping,
        LineFault::UnknownFlow,
        LineFault::FlowWithoutTrain,
        LineFault::TrainWithExits,
    ];

    impl LineFault {
        fn introduce_in(self, line_file: &mut LineFile) {
            match self {
                Self::NoStep => line_file.steps.clear(),
                Self::NoPlace => line_file.steps[0].places = 0,
                Self::NoExpectedDays => line_file.steps[0].expected_days = 0.0,
                Self::UnknownRequirement => {
                    line_file.steps[0].requires = vec!["coffee".to_string()];
                }
                Self::StorageWithoutName => storage_of(line_file).name = String::new(),
                Self::StorageWithoutCapacity => storage_of(line_file).capacity = Some(0),
                Self::EmptyPriorityPrefix => {
                    storage_of(line_file).priority_prefix = Some(String::new());
                }
                Self::TwoDestinations => {
                    line_file.feeds = Some("other".to_string());
                    line_file.ends_at = Some("released".to_string());
                }
                Self::NoDestination => {
                    line_file.feeds = None;
                    line_file.ends_at = None;
                }
                Self::EmptyCategory => line_file.category = Some(String::new()),
                Self::UnknownShipping => line_file.ships_by = Some("boat".to_string()),
                Self::UnknownFlow => line_file.flows = Some("sideways".to_string()),
                Self::FlowWithoutTrain => {
                    line_file.ships_by = None;
                    line_file.flows = Some("up".to_string());
                }
                Self::TrainWithExits => {
                    line_file.ships_by = Some("train".to_string());
                    line_file.exits = vec![ExitFile {
                        name: "Dropped".to_string(),
                        label: "dev::dropped".to_string(),
                    }];
                }
            }
        }

        fn reported_by(error: &ConfigError) -> Self {
            match error {
                ConfigError::LineWithoutSteps { .. } => Self::NoStep,
                ConfigError::PlacesBelowOne { .. } => Self::NoPlace,
                ConfigError::ExpectedDaysNotPositive { .. } => Self::NoExpectedDays,
                ConfigError::UnknownRequirement { .. } => Self::UnknownRequirement,
                ConfigError::StorageWithoutName { .. } => Self::StorageWithoutName,
                ConfigError::StorageCapacityZero { .. } => Self::StorageWithoutCapacity,
                ConfigError::StoragePriorityPrefixEmpty { .. } => Self::EmptyPriorityPrefix,
                ConfigError::LineDestination {
                    keys_given: "both", ..
                } => Self::TwoDestinations,
                ConfigError::LineDestination { .. } => Self::NoDestination,
                ConfigError::CategoryEmpty { .. } => Self::EmptyCategory,
                ConfigError::UnknownShipping { .. } => Self::UnknownShipping,
                ConfigError::UnknownFlow { .. } => Self::UnknownFlow,
                ConfigError::FlowsWithoutTrain { .. } => Self::FlowWithoutTrain,
                ConfigError::TrainLineWithExits { .. } => Self::TrainWithExits,
                other => panic!("not a fault of one line: {other}"),
            }
        }
    }

    /// The storage of the line, a valid one being added when it has none.
    fn storage_of(line_file: &mut LineFile) -> &mut StorageFile {
        line_file.storage.get_or_insert_with(|| StorageFile {
            name: "Backlog".to_string(),
            label: "dev::backlog".to_string(),
            capacity: None,
            priority_prefix: None,
        })
    }

    #[test]
    fn of_two_faults_of_a_line_the_first_looked_for_is_reported() {
        for (index, earlier_fault) in LINE_FAULTS_IN_ORDER.into_iter().enumerate() {
            for later_fault in &LINE_FAULTS_IN_ORDER[index + 1..] {
                let mut line_file = line(vec![step(1, 1.0, &[])], None, Some("released"));
                // The later fault first: when both set the same key, the earlier one stays.
                later_fault.introduce_in(&mut line_file);
                earlier_fault.introduce_in(&mut line_file);
                let error = validate_line("development", &line_file).unwrap_err();
                assert_eq!(
                    LineFault::reported_by(&error),
                    earlier_fault,
                    "with {later_fault:?} on the same line"
                );
            }
        }
    }

    #[test]
    fn a_fault_of_the_first_step_is_reported_before_one_of_the_second() {
        let steps = vec![step(1, 1.0, &["coffee"]), step(0, 1.0, &[])];
        let error = validate_line("development", &line(steps, None, Some("released"))).unwrap_err();
        assert!(matches!(error, ConfigError::UnknownRequirement { .. }));
    }
}
