mod named_label;
mod validate_labels_of_line;
mod validate_step;
mod validate_storage;

use crate::aggregates::floor_configuration::check_scope::ALL_LINES;
use crate::aggregates::floor_configuration::exit::Exit;
use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::aggregates::floor_configuration::parked_tank::ParkedTank;
use crate::aggregates::floor_configuration::shipping::Shipping;
use crate::aggregates::floor_configuration::step::Step;
use crate::aggregates::floor_configuration::storage::Storage;
use crate::computed::floor_plan::exit_plan::ExitPlan;
use crate::computed::floor_plan::line_destination::LineDestination;
use crate::computed::floor_plan::line_plan::LinePlan;
use crate::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use crate::computed::floor_plan::step_plan::StepPlan;
use crate::computed::floor_plan::storage_plan::StoragePlan;
use crate::label::Label;

use crate::aggregates::floor_configuration::line::Line;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validate_line::named_label::NamedLabel;
use crate::computed::checks_of_configuration::validate_line::validate_labels_of_line::validate_labels_of_line;
use crate::computed::checks_of_configuration::validate_line::validate_step::validate_step;
use crate::computed::checks_of_configuration::validate_line::validate_storage::validate_storage;
use crate::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};

/// Validates everything about one line that can be checked without looking at the other lines.
pub fn validate_line(line: &Line) -> Validated<LinePlan> {
    let steps: Validated<Vec<StepPlan>> = validated_steps(line);
    let exits: Validated<Vec<ExitPlan>> = validated_exits(line);
    let storage: Validated<Option<StoragePlan>> = validated_storage(line);
    let parked_tanks: Validated<Vec<ParkedTankPlan>> = validated_parked_tanks(line);
    let destination: Validated<LineDestination> = validated_destination(line);
    let main_label: Validated<Label> = validated_main_label(line);
    let line_only: Validated<Option<LineOnly>> = validated_only(line);
    let factory_name: Validated<String> = validated_factory_name(line);
    sound_unless(
        [
            line_key_faults(&line.key),
            faults_of(&steps),
            faults_of(&exits),
            faults_of(&storage),
            faults_of(&parked_tanks),
            faults_of(&destination),
            faults_of(&main_label),
            faults_of(&line_only),
            vehicle_of_feeding_line(line),
            faults_of(&factory_name),
        ]
        .concat(),
    )?;
    let line_plan: LinePlan = LinePlan {
        key: line.key.clone(),
        name: line.name.clone(),
        factory_name: factory_name?,
        steps: steps?,
        exits: exits?,
        storage: storage?,
        main_label: main_label?,
        only: line_only?,
        ships_by: line.ships_by.unwrap_or_default(),
        group: line.group.clone(),
        parked_tanks: parked_tanks?,
        destination: destination?,
    };
    validate_labels_of_line(&line_plan)?;
    Ok(line_plan)
}

/// A check could not name a line keyed `all`: it would apply to every line instead.
fn line_key_faults(line_key: &str) -> Vec<PlacedFault> {
    if line_key == ALL_LINES {
        vec![ConfigurationFault::LineKeyedAll.at(ConfigurationPlace::line(line_key))]
    } else {
        vec![]
    }
}

fn validated_steps(line: &Line) -> Validated<Vec<StepPlan>> {
    if line.steps.is_empty() {
        return Err(vec![
            ConfigurationFault::LineWithoutSteps {
                line_key: line.key.clone(),
            }
            .at(ConfigurationPlace::line(&line.key).key("steps")),
        ]);
    }
    all_sound(
        line.steps
            .iter()
            .enumerate()
            .map(|(step_index, step): (usize, &Step)| validate_step(&line.key, step_index, step)),
    )
}

/// A line need not have a storage.
fn validated_storage(line: &Line) -> Validated<Option<StoragePlan>> {
    line.storage
        .as_ref()
        .map(|storage: &Storage| validate_storage(&line.key, storage))
        .transpose()
}

fn validated_destination(line: &Line) -> Validated<LineDestination> {
    let keys_given: &str = match (&line.feeds, &line.ends_at) {
        (Some(target_line_key), None) => {
            return Ok(LineDestination::Feeds {
                line_key: target_line_key.clone(),
            });
        }
        (None, Some(final_state)) => {
            return Ok(LineDestination::EndsAt {
                final_state: final_state.clone(),
            });
        }
        (Some(_), Some(_)) => "both",
        (None, None) => "neither",
    };
    // At the line: the fault is of two fields.
    Err(vec![
        ConfigurationFault::LineDestination {
            line_key: line.key.clone(),
            keys_given,
        }
        .at(ConfigurationPlace::line(&line.key)),
    ])
}

fn validated_main_label(line: &Line) -> Validated<Label> {
    line.main_label
        .clone()
        .filter(|main_label: &Label| !main_label.is_blank())
        .ok_or_else(|| {
            vec![
                ConfigurationFault::LineWithoutMainLabel {
                    line_key: line.key.clone(),
                }
                .at(ConfigurationPlace::line(&line.key).key("main_label")),
            ]
        })
}

/// The vehicle takes work items away at the end of a line, and a line that feeds another has none: its last step leads
/// to the other line.
fn vehicle_of_feeding_line(line: &Line) -> Vec<PlacedFault> {
    let (Some(target_line_key), None): (&Option<String>, &Option<String>) =
        (&line.feeds, &line.ends_at)
    else {
        return vec![];
    };
    let line_key: String = line.key.clone();
    let target_line_key: String = target_line_key.clone();
    let place: ConfigurationPlace = ConfigurationPlace::line(&line.key).key("ships_by");
    match line.ships_by {
        Some(Shipping::Train) => vec![
            ConfigurationFault::FeedingLineShipsByTrain {
                line_key,
                target_line_key,
            }
            .at(place),
        ],
        Some(Shipping::Rocket) => vec![
            ConfigurationFault::FeedingLineShipsByRocket {
                line_key,
                target_line_key,
            }
            .at(place),
        ],
        None => vec![],
    }
}

/// The name as the line writes it, without the spaces around it; whether such a factory exists is not known here.
fn validated_factory_name(line: &Line) -> Validated<String> {
    line.factory_name
        .as_deref()
        .map(str::trim)
        .filter(|factory_name: &&str| !factory_name.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            vec![
                ConfigurationFault::LineWithoutFactory {
                    line_key: line.key.clone(),
                }
                .at(ConfigurationPlace::line(&line.key).key("factory")),
            ]
        })
}

fn validated_exits(line: &Line) -> Validated<Vec<ExitPlan>> {
    let exits_place: ConfigurationPlace = ConfigurationPlace::line(&line.key).key("exits");
    all_sound(
        line.exits
            .iter()
            .enumerate()
            .map(|(exit_index, exit): (usize, &Exit)| {
                let named_label: NamedLabel = NamedLabel {
                    line_key: &line.key,
                    line_part: "exit",
                    list_position: exit_index,
                    name: &exit.name,
                    label: &exit.label,
                    configuration_place: exits_place.clone().list_position(exit_index),
                };
                sound_unless(named_label.faults())?;
                Ok(ExitPlan {
                    name: exit.name.clone(),
                    label: exit.label.clone(),
                })
            }),
    )
}

/// The check of the main labels takes any `only` for a restriction, so one that restricts nothing would let two lines take
/// the same work item.
fn validated_only(line: &Line) -> Validated<Option<LineOnly>> {
    let Some(line_only): &Option<LineOnly> = &line.only else {
        return Ok(None);
    };
    if line_only.client.is_none() && line_only.by_email.is_none() {
        return Err(vec![
            ConfigurationFault::OnlyWithoutRestriction {
                line_key: line.key.clone(),
            }
            .at(ConfigurationPlace::line(&line.key).key("only")),
        ]);
    }
    Ok(Some(line_only.clone()))
}

fn validated_parked_tanks(line: &Line) -> Validated<Vec<ParkedTankPlan>> {
    let parked_tanks_place: ConfigurationPlace =
        ConfigurationPlace::line(&line.key).key("parked_tanks");
    all_sound(line.parked_tanks.iter().enumerate().map(
        |(parked_tank_index, parked_tank): (usize, &ParkedTank)| {
            let named_label: NamedLabel = NamedLabel {
                line_key: &line.key,
                line_part: "parked tank",
                list_position: parked_tank_index,
                name: &parked_tank.name,
                label: &parked_tank.label,
                configuration_place: parked_tanks_place.clone().list_position(parked_tank_index),
            };
            sound_unless(named_label.faults())?;
            Ok(ParkedTankPlan {
                name: parked_tank.name.clone(),
                label: parked_tank.label.clone(),
            })
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::floor_configuration::step_requirement::StepRequirement;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    fn doing_step() -> Step {
        Step {
            name: "Doing".to_string(),
            label: Label::from("dev::doing"),
            place_count: 1,
            expected_days: 1.0,
            requires: vec![],
        }
    }

    const DEVELOPMENT_LINE_KEY: &str = "development";
    /// The line that a line under test feeds.
    const FED_LINE_KEY: &str = "support";

    /// A valid line of the factory `Main`: one step, an end, nothing optional.
    fn development_line() -> Line {
        Line {
            key: DEVELOPMENT_LINE_KEY.to_string(),
            name: "Development".to_string(),
            factory_name: Some("Main".to_string()),
            main_label: Some(Label::from("cat::dev")),
            only: None,
            group: None,
            parked_tanks: vec![],
            ships_by: None,
            steps: vec![doing_step()],
            exits: vec![],
            storage: None,
            feeds: None,
            ends_at: Some("released".to_string()),
        }
    }

    fn development_line_with_step(step: Step) -> Line {
        Line {
            steps: vec![step],
            ..development_line()
        }
    }

    fn validated_development(line: &Line) -> Validated<LinePlan> {
        validate_line(line)
    }

    #[test]
    fn a_line_without_steps_is_rejected_naming_it() {
        let line: Line = Line {
            steps: vec![],
            ..development_line()
        };
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutSteps { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    fn place_of_only_fault(line: &Line) -> String {
        let placed_fault: PlacedFault = validated_development(line).only_placed_fault();
        placed_fault.configuration_place.to_string()
    }

    #[test]
    fn a_blank_step_name_is_refused_at_the_name() {
        let mut line: Line = development_line();
        line.steps[0].name = " ".to_string();
        assert_eq!(
            place_of_only_fault(&line),
            "lines.development.steps[0].name"
        );
    }

    #[test]
    fn a_blank_step_label_is_refused_at_the_label() {
        let mut line: Line = development_line();
        line.steps[0].label = Label::from("");
        assert_eq!(
            place_of_only_fault(&line),
            "lines.development.steps[0].label"
        );
    }

    #[test]
    fn a_blank_exit_name_is_refused_at_the_name() {
        let mut line: Line = development_line();
        exit_of(&mut line).name = String::new();
        assert_eq!(
            place_of_only_fault(&line),
            "lines.development.exits[0].name"
        );
    }

    #[test]
    fn a_blank_exit_label_is_refused_at_the_label() {
        let mut line: Line = development_line();
        exit_of(&mut line).label = Label::from(" ");
        assert_eq!(
            place_of_only_fault(&line),
            "lines.development.exits[0].label"
        );
    }

    #[test]
    fn a_blank_parked_tank_name_is_refused_at_the_name() {
        let mut line: Line = development_line();
        parked_tank_of(&mut line).name = " ".to_string();
        assert_eq!(
            place_of_only_fault(&line),
            "lines.development.parked_tanks[0].name"
        );
    }

    #[test]
    fn a_blank_parked_tank_label_is_refused_at_the_label() {
        let mut line: Line = development_line();
        parked_tank_of(&mut line).label = Label::from("");
        assert_eq!(
            place_of_only_fault(&line),
            "lines.development.parked_tanks[0].label"
        );
    }

    const NO_RESTRICTION: LineOnly = LineOnly {
        client: None,
        by_email: None,
    };

    #[test]
    fn an_only_that_restricts_nothing_is_refused() {
        let line: Line = Line {
            only: Some(NO_RESTRICTION),
            ..development_line()
        };
        let placed_fault: PlacedFault = validated_development(&line).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::OnlyWithoutRestriction { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.development.only"
        );
    }

    #[test]
    fn a_line_only_for_work_items_not_created_by_email_is_accepted() {
        let line: Line = Line {
            only: Some(LineOnly {
                by_email: Some(false),
                ..NO_RESTRICTION
            }),
            ..development_line()
        };
        assert!(validated_development(&line).is_ok());
    }

    #[test]
    fn a_line_keyed_all_is_refused() {
        let line: Line = Line {
            key: "all".to_string(),
            ..development_line()
        };
        let placed_fault: PlacedFault = validate_line(&line).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::LineKeyedAll
        ));
        assert_eq!(placed_fault.configuration_place.to_string(), "lines.all");
    }

    #[test]
    fn a_step_without_a_place_is_rejected_naming_it() {
        let line: Line = development_line_with_step(Step {
            place_count: 0,
            ..doing_step()
        });
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::PlaceCountBelowOne { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("`Doing` of line `development`")
        );
    }

    #[test]
    fn a_step_expecting_no_day_is_rejected() {
        let line: Line = development_line_with_step(Step {
            expected_days: 0.0,
            ..doing_step()
        });
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::ExpectedDaysNotPositive { .. }
        ));
    }

    #[test]
    fn the_known_requirements_of_a_step_are_accepted() {
        let line: Line = development_line_with_step(Step {
            requires: vec![StepRequirement::MergeRequest, StepRequirement::Reviewer],
            ..doing_step()
        });
        assert_eq!(
            validated_development(&line).unwrap().steps[0].requires,
            vec![StepRequirement::MergeRequest, StepRequirement::Reviewer]
        );
    }

    #[test]
    fn a_line_keeps_the_main_label_it_names() {
        assert_eq!(
            validated_development(&development_line())
                .unwrap()
                .main_label,
            Label::from("cat::dev")
        );
    }

    #[test]
    fn a_line_without_a_main_label_or_with_a_blank_one_is_refused_at_its_main_label() {
        for main_label in [None, Some(Label::from(" "))] {
            let line: Line = Line {
                main_label,
                ..development_line()
            };
            let placed_fault: PlacedFault = validated_development(&line).only_placed_fault();
            assert_eq!(
                placed_fault.to_string(),
                "lines.development.main_label: line `development` has no main label; write the GitLab label that puts a work item on this line, for example main_label: \"cat::development\""
            );
        }
    }

    #[test]
    fn a_line_stands_in_the_factory_it_names_without_the_spaces_around_the_name() {
        let line: Line = Line {
            factory_name: Some(" From us ".to_string()),
            ..development_line()
        };
        assert_eq!(
            validated_development(&line).unwrap().factory_name,
            "From us"
        );
    }

    #[test]
    fn a_line_naming_no_factory_is_rejected_naming_the_line() {
        let line: Line = Line {
            factory_name: None,
            ..development_line()
        };
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutFactory { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_line_with_a_blank_factory_is_rejected() {
        let line: Line = Line {
            factory_name: Some(" ".to_string()),
            ..development_line()
        };
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutFactory { .. }
        ));
    }

    #[test]
    fn a_line_that_feeds_another_but_also_ends_is_rejected() {
        let line: Line = Line {
            feeds: Some(FED_LINE_KEY.to_string()),
            ends_at: Some("released".to_string()),
            ..development_line()
        };
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(configuration_fault.to_string().contains("but has both"));
    }

    #[test]
    fn a_line_that_neither_feeds_another_nor_ends_is_rejected() {
        let line: Line = Line {
            feeds: None,
            ends_at: None,
            ..development_line()
        };
        let configuration_fault: ConfigurationFault = validated_development(&line).only_fault();
        assert!(configuration_fault.to_string().contains("but has neither"));
    }

    #[test]
    fn a_line_shipping_by_train_that_feeds_another_is_refused_at_its_vehicle() {
        let mut line: Line = development_line();
        LineFault::TrainOnFeedingLine.introduce_in(&mut line);
        assert_eq!(place_of_only_fault(&line), "lines.development.ships_by");
    }

    #[test]
    fn a_line_shipping_by_rocket_that_feeds_another_is_refused_at_its_vehicle() {
        let mut line: Line = development_line();
        LineFault::RocketOnFeedingLine.introduce_in(&mut line);
        assert_eq!(place_of_only_fault(&line), "lines.development.ships_by");
    }

    #[test]
    fn the_message_about_a_rocket_on_a_feeding_line_says_to_leave_the_vehicle_out() {
        let mut line: Line = development_line();
        LineFault::RocketOnFeedingLine.introduce_in(&mut line);
        let fault_message: String = validated_development(&line).only_fault().to_string();
        assert!(
            fault_message.contains("leave `ships_by` out"),
            "{fault_message}"
        );
    }

    #[test]
    fn a_line_that_ends_may_say_that_it_ships_by_rocket() {
        let line: Line = Line {
            ships_by: Some(Shipping::Rocket),
            ..development_line()
        };
        assert!(validated_development(&line).is_ok());
    }

    /// Everything that can be wrong with one line, in the order it is looked for.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum LineFault {
        NoStep,
        StepWithoutName,
        StepWithoutLabel,
        NoPlace,
        NoExpectedDays,
        ExitWithoutName,
        ExitWithoutLabel,
        StorageWithoutName,
        StorageWithoutCapacity,
        EmptyPriorityPrefix,
        ParkedTankWithoutName,
        ParkedTankWithoutLabel,
        TwoDestinations,
        NoDestination,
        NoMainLabel,
        EmptyOnly,
        TrainOnFeedingLine,
        RocketOnFeedingLine,
        NoFactory,
        LabelUsedTwice,
    }

    const LINE_FAULTS_IN_ORDER: [LineFault; 20] = [
        LineFault::NoStep,
        LineFault::StepWithoutName,
        LineFault::StepWithoutLabel,
        LineFault::NoPlace,
        LineFault::NoExpectedDays,
        LineFault::ExitWithoutName,
        LineFault::ExitWithoutLabel,
        LineFault::StorageWithoutName,
        LineFault::StorageWithoutCapacity,
        LineFault::EmptyPriorityPrefix,
        LineFault::ParkedTankWithoutName,
        LineFault::ParkedTankWithoutLabel,
        LineFault::TwoDestinations,
        LineFault::NoDestination,
        LineFault::NoMainLabel,
        LineFault::EmptyOnly,
        LineFault::TrainOnFeedingLine,
        LineFault::RocketOnFeedingLine,
        LineFault::NoFactory,
        LineFault::LabelUsedTwice,
    ];

    impl LineFault {
        fn introduce_in(self, line: &mut Line) {
            match self {
                Self::NoStep => line.steps.clear(),
                Self::StepWithoutName => line.steps[0].name = String::new(),
                Self::StepWithoutLabel => line.steps[0].label = Label::from(""),
                Self::NoPlace => line.steps[0].place_count = 0,
                Self::NoExpectedDays => line.steps[0].expected_days = 0.0,
                Self::ExitWithoutName => exit_of(line).name = String::new(),
                Self::ExitWithoutLabel => exit_of(line).label = Label::from(""),
                Self::StorageWithoutName => storage_of(line).name = String::new(),
                Self::StorageWithoutCapacity => storage_of(line).capacity = Some(0),
                Self::EmptyPriorityPrefix => {
                    storage_of(line).priority_prefix = Some(String::new());
                }
                Self::ParkedTankWithoutName => {
                    parked_tank_of(line).name = String::new();
                }
                Self::ParkedTankWithoutLabel => {
                    parked_tank_of(line).label = Label::from("");
                }
                Self::TwoDestinations => {
                    line.feeds = Some(FED_LINE_KEY.to_string());
                    line.ends_at = Some("released".to_string());
                }
                Self::NoDestination => {
                    line.feeds = None;
                    line.ends_at = None;
                }
                Self::NoMainLabel => line.main_label = None,
                Self::EmptyOnly => line.only = Some(NO_RESTRICTION),
                Self::TrainOnFeedingLine => {
                    line.ships_by = Some(Shipping::Train);
                    line.feeds = Some(FED_LINE_KEY.to_string());
                    line.ends_at = None;
                }
                Self::RocketOnFeedingLine => {
                    line.ships_by = Some(Shipping::Rocket);
                    line.feeds = Some(FED_LINE_KEY.to_string());
                    line.ends_at = None;
                }
                Self::NoFactory => line.factory_name = None,
                Self::LabelUsedTwice => exit_of(line).label = Label::from("dev::doing"),
            }
        }

        fn reported_by(configuration_fault: &ConfigurationFault) -> Self {
            match configuration_fault {
                ConfigurationFault::LineWithoutSteps { .. } => Self::NoStep,
                ConfigurationFault::LinePartWithoutName { line_part, .. } => match *line_part {
                    "step" => Self::StepWithoutName,
                    "exit" => Self::ExitWithoutName,
                    _ => Self::ParkedTankWithoutName,
                },
                ConfigurationFault::LinePartWithoutLabel { line_part, .. } => match *line_part {
                    "step" => Self::StepWithoutLabel,
                    "exit" => Self::ExitWithoutLabel,
                    _ => Self::ParkedTankWithoutLabel,
                },
                ConfigurationFault::PlaceCountBelowOne { .. } => Self::NoPlace,
                ConfigurationFault::ExpectedDaysNotPositive { .. } => Self::NoExpectedDays,
                ConfigurationFault::StorageWithoutName { .. } => Self::StorageWithoutName,
                ConfigurationFault::StorageCapacityZero { .. } => Self::StorageWithoutCapacity,
                ConfigurationFault::StoragePriorityPrefixEmpty { .. } => Self::EmptyPriorityPrefix,
                ConfigurationFault::LineDestination {
                    keys_given: "both", ..
                } => Self::TwoDestinations,
                ConfigurationFault::LineDestination { .. } => Self::NoDestination,
                ConfigurationFault::LineWithoutMainLabel { .. } => Self::NoMainLabel,
                ConfigurationFault::OnlyWithoutRestriction { .. } => Self::EmptyOnly,
                ConfigurationFault::FeedingLineShipsByTrain { .. } => Self::TrainOnFeedingLine,
                ConfigurationFault::FeedingLineShipsByRocket { .. } => Self::RocketOnFeedingLine,
                ConfigurationFault::LineWithoutFactory { .. } => Self::NoFactory,
                ConfigurationFault::DuplicateLabel { .. } => Self::LabelUsedTwice,
                other => panic!("not a fault of one line: {other}"),
            }
        }
    }

    /// The storage of the line, a valid one being added when it has none.
    fn storage_of(line: &mut Line) -> &mut Storage {
        line.storage.get_or_insert_with(|| Storage {
            name: "Backlog".to_string(),
            label: Label::from("dev::backlog"),
            capacity: None,
            priority_prefix: None,
        })
    }

    /// The first exit of the line, a valid one being added when it has none.
    fn exit_of(line: &mut Line) -> &mut Exit {
        if line.exits.is_empty() {
            line.exits.push(Exit {
                name: "Dropped".to_string(),
                label: Label::from("dev::dropped"),
            });
        }
        &mut line.exits[0]
    }

    /// The first parked tank of the line, a valid one being added when it has none.
    fn parked_tank_of(line: &mut Line) -> &mut ParkedTank {
        if line.parked_tanks.is_empty() {
            line.parked_tanks.push(ParkedTank {
                name: "On hold".to_string(),
                label: Label::from("dev::on-hold"),
            });
        }
        &mut line.parked_tanks[0]
    }

    #[test]
    fn of_two_faults_of_a_line_the_first_looked_for_is_reported_first() {
        for (fault_index, earlier_fault) in LINE_FAULTS_IN_ORDER.into_iter().enumerate() {
            for later_fault in &LINE_FAULTS_IN_ORDER[fault_index + 1..] {
                let mut line: Line = development_line();
                // The later fault first: when both set the same key, the earlier one stays.
                later_fault.introduce_in(&mut line);
                earlier_fault.introduce_in(&mut line);
                let configuration_fault: ConfigurationFault =
                    validated_development(&line).first_fault();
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
        let line: Line = Line {
            steps: vec![
                Step {
                    expected_days: 0.0,
                    ..doing_step()
                },
                Step {
                    place_count: 0,
                    ..doing_step()
                },
            ],
            ..development_line()
        };
        let configuration_fault: ConfigurationFault = validated_development(&line).first_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::ExpectedDaysNotPositive { .. }
        ));
    }
}
