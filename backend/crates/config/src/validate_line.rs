mod validate_step;
mod validate_storage;

use factory_domain::line::{
    ColumnFlow, Exit, Line, LineDestination, LineOnly, ParkedTank, Shipping,
};
use factory_domain::step::Step;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validate_line::validate_step::validate_step;
use crate::validate_line::validate_storage::validate_storage;
use crate::validated::{Validated, all_sound, faults_of, sound_unless};
use crate::written_floor_configuration::WrittenLine;

/// Validates everything about one line that can be checked without looking at the other lines.
pub fn validate_line(line_key: &str, written_line: &WrittenLine) -> Validated<Line> {
    let steps = validated_steps(line_key, written_line);
    let storage = written_line
        .storage
        .as_ref()
        .map(|written_storage| validate_storage(line_key, written_storage))
        .transpose();
    let destination = validated_destination(line_key, written_line);
    let category = validated_category(line_key, written_line);
    let ships_by = validated_shipping(line_key, written_line);
    let flows = validated_flow(line_key, written_line);
    let factory_name = validated_factory_name(line_key, written_line);
    let shipping_mismatches = match &ships_by {
        Ok(shipping) => shipping_mismatches(line_key, written_line, *shipping),
        Err(_) => vec![],
    };
    sound_unless(
        [
            faults_of(&steps),
            faults_of(&storage),
            faults_of(&destination),
            faults_of(&category),
            faults_of(&ships_by),
            faults_of(&flows),
            shipping_mismatches,
            faults_of(&factory_name),
        ]
        .concat(),
    )?;
    Ok(Line {
        key: line_key.to_string(),
        name: written_line.name.clone(),
        factory_name: factory_name?,
        steps: steps?,
        exits: exits(written_line),
        storage: storage?,
        category: category?,
        only: line_only(written_line),
        ships_by: ships_by?,
        group: written_line.group.clone(),
        flows: flows?,
        parked: parked_tanks(written_line),
        destination: destination?,
    })
}

fn validated_steps(line_key: &str, written_line: &WrittenLine) -> Validated<Vec<Step>> {
    if written_line.steps.is_empty() {
        return Err(vec![
            ConfigurationFault::LineWithoutSteps {
                line_key: line_key.to_string(),
            }
            .at(ConfigurationPlace::line(line_key).key("steps")),
        ]);
    }
    all_sound(
        written_line
            .steps
            .iter()
            .enumerate()
            .map(|(step_index, written_step)| validate_step(line_key, step_index, written_step)),
    )
}

fn validated_destination(line_key: &str, written_line: &WrittenLine) -> Validated<LineDestination> {
    let keys_given = match (&written_line.feeds, &written_line.ends_at) {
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
    // At the line: the fault is of two fields.
    Err(vec![
        ConfigurationFault::LineDestination {
            line_key: line_key.to_string(),
            keys_given,
        }
        .at(ConfigurationPlace::line(line_key)),
    ])
}

fn validated_category(line_key: &str, written_line: &WrittenLine) -> Validated<Option<String>> {
    let category = written_line.category.clone();
    if category
        .as_ref()
        .is_some_and(|category| category.trim().is_empty())
    {
        return Err(vec![
            ConfigurationFault::CategoryEmpty {
                line_key: line_key.to_string(),
            }
            .at(ConfigurationPlace::line(line_key).key("category")),
        ]);
    }
    Ok(category)
}

fn validated_shipping(line_key: &str, written_line: &WrittenLine) -> Validated<Shipping> {
    match written_line.ships_by.as_deref() {
        None | Some("rocket") => Ok(Shipping::Rocket),
        Some("train") => Ok(Shipping::Train),
        Some(unknown_shipping) => Err(vec![
            ConfigurationFault::UnknownShipping {
                line_key: line_key.to_string(),
                shipping: unknown_shipping.to_string(),
            }
            .at(ConfigurationPlace::line(line_key).key("ships_by")),
        ]),
    }
}

fn validated_flow(line_key: &str, written_line: &WrittenLine) -> Validated<ColumnFlow> {
    match written_line.flows.as_deref() {
        None | Some("down") => Ok(ColumnFlow::Down),
        Some("up") => Ok(ColumnFlow::Up),
        Some(unknown_flow) => Err(vec![
            ConfigurationFault::UnknownFlow {
                line_key: line_key.to_string(),
                flow: unknown_flow.to_string(),
            }
            .at(ConfigurationPlace::line(line_key).key("flows")),
        ]),
    }
}

/// What the line writes that its way of shipping does not allow. A line shipping by train is drawn as a column, which
/// has no place for exit chests; only a column may say which way it flows.
fn shipping_mismatches(
    line_key: &str,
    written_line: &WrittenLine,
    shipping: Shipping,
) -> Vec<PlacedFault> {
    let line_place = ConfigurationPlace::line(line_key);
    let ships_by_train = shipping == Shipping::Train;
    let mut placed_faults = vec![];
    if written_line.flows.is_some() && !ships_by_train {
        placed_faults.push(
            ConfigurationFault::FlowsWithoutTrain {
                line_key: line_key.to_string(),
            }
            .at(line_place.clone().key("flows")),
        );
    }
    if ships_by_train && !written_line.exits.is_empty() {
        placed_faults.push(
            ConfigurationFault::TrainLineWithExits {
                line_key: line_key.to_string(),
            }
            .at(line_place.key("exits")),
        );
    }
    placed_faults
}

/// The name as the line writes it, without the spaces around it; whether such a factory exists is not known here.
fn validated_factory_name(line_key: &str, written_line: &WrittenLine) -> Validated<String> {
    written_line
        .factory_name
        .as_deref()
        .map(str::trim)
        .filter(|factory_name| !factory_name.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            vec![
                ConfigurationFault::LineWithoutFactory {
                    line_key: line_key.to_string(),
                }
                .at(ConfigurationPlace::line(line_key).key("factory")),
            ]
        })
}

fn exits(written_line: &WrittenLine) -> Vec<Exit> {
    written_line
        .exits
        .iter()
        .map(|written_exit| Exit {
            name: written_exit.name.clone(),
            label: written_exit.label.clone(),
        })
        .collect()
}

fn line_only(written_line: &WrittenLine) -> Option<LineOnly> {
    written_line
        .only
        .as_ref()
        .map(|written_line_only| LineOnly {
            client: written_line_only.client.clone(),
            by_email: written_line_only.by_email,
            no_other_category: written_line_only.no_other_category,
        })
}

fn parked_tanks(written_line: &WrittenLine) -> Vec<ParkedTank> {
    written_line
        .parked
        .iter()
        .map(|written_parked_tank| ParkedTank {
            name: written_parked_tank.name.clone(),
            label: written_parked_tank.label.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_refused_configuration::RefusedConfiguration;
    use factory_domain::step::StepRequirement;

    use crate::written_floor_configuration::{WrittenExit, WrittenStep, WrittenStorage};

    fn written_doing_step() -> WrittenStep {
        WrittenStep {
            name: "Doing".to_string(),
            label: "dev::doing".to_string(),
            places: 1,
            expected_days: 1.0,
            requires: vec![],
        }
    }

    /// A valid line of the factory `Main`: one step, an end, nothing optional.
    fn written_development_line() -> WrittenLine {
        WrittenLine {
            name: "Development".to_string(),
            factory_name: Some("Main".to_string()),
            category: None,
            only: None,
            group: None,
            flows: None,
            parked: vec![],
            ships_by: None,
            steps: vec![written_doing_step()],
            exits: vec![],
            storage: None,
            feeds: None,
            ends_at: Some("released".to_string()),
        }
    }

    fn written_development_line_with_step(written_step: WrittenStep) -> WrittenLine {
        WrittenLine {
            steps: vec![written_step],
            ..written_development_line()
        }
    }

    fn validated_development(written_line: &WrittenLine) -> Validated<Line> {
        validate_line("development", written_line)
    }

    #[test]
    fn a_line_without_steps_is_rejected_naming_it() {
        let written_line = WrittenLine {
            steps: vec![],
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutSteps { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_step_without_a_place_is_rejected_naming_it() {
        let written_line = written_development_line_with_step(WrittenStep {
            places: 0,
            ..written_doing_step()
        });
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::PlacesBelowOne { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("`Doing` of line `development`")
        );
    }

    #[test]
    fn a_step_expecting_no_day_is_rejected() {
        let written_line = written_development_line_with_step(WrittenStep {
            expected_days: 0.0,
            ..written_doing_step()
        });
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::ExpectedDaysNotPositive { .. }
        ));
    }

    #[test]
    fn a_step_with_an_unknown_requirement_is_rejected() {
        let written_line = written_development_line_with_step(WrittenStep {
            requires: vec!["coffee".to_string()],
            ..written_doing_step()
        });
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownRequirement { .. }
        ));
    }

    #[test]
    fn the_known_requirements_of_a_step_are_accepted() {
        let written_line = written_development_line_with_step(WrittenStep {
            requires: vec!["merge_request".to_string(), "reviewer".to_string()],
            ..written_doing_step()
        });
        assert_eq!(
            validated_development(&written_line).unwrap().steps[0].requires,
            vec![StepRequirement::MergeRequest, StepRequirement::Reviewer]
        );
    }

    #[test]
    fn a_line_keeps_the_category_it_names() {
        let written_line = WrittenLine {
            category: Some("cat::dev".to_string()),
            ..written_development_line()
        };
        assert_eq!(
            validated_development(&written_line).unwrap().category,
            Some("cat::dev".to_string())
        );
    }

    #[test]
    fn a_line_naming_no_category_has_none() {
        assert_eq!(
            validated_development(&written_development_line())
                .unwrap()
                .category,
            None
        );
    }

    #[test]
    fn an_empty_category_is_rejected() {
        let written_line = WrittenLine {
            category: Some(" ".to_string()),
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::CategoryEmpty { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_line_stands_in_the_factory_it_names() {
        let written_line = WrittenLine {
            factory_name: Some(" From us ".to_string()),
            ..written_development_line()
        };
        assert_eq!(
            validated_development(&written_line).unwrap().factory_name,
            "From us"
        );
    }

    #[test]
    fn a_line_naming_no_factory_is_rejected_naming_the_line() {
        let written_line = WrittenLine {
            factory_name: None,
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutFactory { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_line_with_a_blank_factory_is_rejected() {
        let written_line = WrittenLine {
            factory_name: Some(" ".to_string()),
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutFactory { .. }
        ));
    }

    #[test]
    fn a_line_that_feeds_another_but_also_ends_is_rejected() {
        let written_line = WrittenLine {
            feeds: Some("other".to_string()),
            ends_at: Some("released".to_string()),
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(configuration_fault.to_string().contains("but has both"));
    }

    #[test]
    fn a_line_that_neither_feeds_another_nor_ends_is_rejected() {
        let written_line = WrittenLine {
            feeds: None,
            ends_at: None,
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).only_fault();
        assert!(configuration_fault.to_string().contains("but has neither"));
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
        NoFactory,
    }

    const LINE_FAULTS_IN_ORDER: [LineFault; 15] = [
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
        LineFault::NoFactory,
    ];

    impl LineFault {
        fn introduce_in(self, written_line: &mut WrittenLine) {
            match self {
                Self::NoStep => written_line.steps.clear(),
                Self::NoPlace => written_line.steps[0].places = 0,
                Self::NoExpectedDays => written_line.steps[0].expected_days = 0.0,
                Self::UnknownRequirement => {
                    written_line.steps[0].requires = vec!["coffee".to_string()];
                }
                Self::StorageWithoutName => storage_of(written_line).name = String::new(),
                Self::StorageWithoutCapacity => storage_of(written_line).capacity = Some(0),
                Self::EmptyPriorityPrefix => {
                    storage_of(written_line).priority_prefix = Some(String::new());
                }
                Self::TwoDestinations => {
                    written_line.feeds = Some("other".to_string());
                    written_line.ends_at = Some("released".to_string());
                }
                Self::NoDestination => {
                    written_line.feeds = None;
                    written_line.ends_at = None;
                }
                Self::EmptyCategory => written_line.category = Some(String::new()),
                Self::UnknownShipping => written_line.ships_by = Some("boat".to_string()),
                Self::UnknownFlow => written_line.flows = Some("sideways".to_string()),
                Self::FlowWithoutTrain => {
                    written_line.ships_by = None;
                    written_line.flows = Some("up".to_string());
                }
                Self::TrainWithExits => {
                    written_line.ships_by = Some("train".to_string());
                    written_line.exits = vec![WrittenExit {
                        name: "Dropped".to_string(),
                        label: "dev::dropped".to_string(),
                    }];
                }
                Self::NoFactory => written_line.factory_name = None,
            }
        }

        fn reported_by(configuration_fault: &ConfigurationFault) -> Self {
            match configuration_fault {
                ConfigurationFault::LineWithoutSteps { .. } => Self::NoStep,
                ConfigurationFault::PlacesBelowOne { .. } => Self::NoPlace,
                ConfigurationFault::ExpectedDaysNotPositive { .. } => Self::NoExpectedDays,
                ConfigurationFault::UnknownRequirement { .. } => Self::UnknownRequirement,
                ConfigurationFault::StorageWithoutName { .. } => Self::StorageWithoutName,
                ConfigurationFault::StorageCapacityZero { .. } => Self::StorageWithoutCapacity,
                ConfigurationFault::StoragePriorityPrefixEmpty { .. } => Self::EmptyPriorityPrefix,
                ConfigurationFault::LineDestination {
                    keys_given: "both", ..
                } => Self::TwoDestinations,
                ConfigurationFault::LineDestination { .. } => Self::NoDestination,
                ConfigurationFault::CategoryEmpty { .. } => Self::EmptyCategory,
                ConfigurationFault::UnknownShipping { .. } => Self::UnknownShipping,
                ConfigurationFault::UnknownFlow { .. } => Self::UnknownFlow,
                ConfigurationFault::FlowsWithoutTrain { .. } => Self::FlowWithoutTrain,
                ConfigurationFault::TrainLineWithExits { .. } => Self::TrainWithExits,
                ConfigurationFault::LineWithoutFactory { .. } => Self::NoFactory,
                other => panic!("not a fault of one line: {other}"),
            }
        }
    }

    /// The storage of the line, a valid one being added when it has none.
    fn storage_of(written_line: &mut WrittenLine) -> &mut WrittenStorage {
        written_line.storage.get_or_insert_with(|| WrittenStorage {
            name: "Backlog".to_string(),
            label: "dev::backlog".to_string(),
            capacity: None,
            priority_prefix: None,
        })
    }

    #[test]
    fn of_two_faults_of_a_line_the_first_looked_for_is_reported_first() {
        for (fault_index, earlier_fault) in LINE_FAULTS_IN_ORDER.into_iter().enumerate() {
            for later_fault in &LINE_FAULTS_IN_ORDER[fault_index + 1..] {
                let mut written_line = written_development_line();
                // The later fault first: when both set the same key, the earlier one stays.
                later_fault.introduce_in(&mut written_line);
                earlier_fault.introduce_in(&mut written_line);
                let configuration_fault = validated_development(&written_line).first_fault();
                assert_eq!(
                    LineFault::reported_by(&configuration_fault),
                    earlier_fault,
                    "with {later_fault:?} on the same line"
                );
            }
        }
    }

    #[test]
    fn a_fault_of_the_first_step_is_reported_before_one_of_the_second() {
        let written_line = WrittenLine {
            steps: vec![
                WrittenStep {
                    requires: vec!["coffee".to_string()],
                    ..written_doing_step()
                },
                WrittenStep {
                    places: 0,
                    ..written_doing_step()
                },
            ],
            ..written_development_line()
        };
        let configuration_fault = validated_development(&written_line).first_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownRequirement { .. }
        ));
    }
}
