mod named_label;
mod validate_labels_of_line;
mod validate_step;
mod validate_storage;

use crate::written_floor_configuration::WrittenExit;
use crate::written_floor_configuration::WrittenParkedTank;
use crate::written_floor_configuration::WrittenStep;
use crate::written_floor_configuration::WrittenStorage;
use factory_domain::check::ALL_LINES;
use factory_domain::label::Label;
use factory_domain::line::{Exit, Line, LineDestination, LineOnly, ParkedTank, Shipping};
use factory_domain::step::Step;
use factory_domain::storage::Storage;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validate_line::named_label::NamedLabel;
use crate::validate_line::validate_labels_of_line::validate_labels_of_line;
use crate::validate_line::validate_step::validate_step;
use crate::validate_line::validate_storage::validate_storage;
use crate::validated::{Validated, all_sound, faults_of, sound_unless};
use crate::written_floor_configuration::{WrittenLine, WrittenLineOnly};

/// Validates everything about one line that can be checked without looking at the other lines.
pub fn validate_line(line_key: &str, written_line: &WrittenLine) -> Validated<Line> {
    let steps: Validated<Vec<Step>> = validated_steps(line_key, written_line);
    let exits: Validated<Vec<Exit>> = validated_exits(line_key, written_line);
    let storage: Validated<Option<Storage>> = validated_storage(line_key, written_line);
    let parked_tanks: Validated<Vec<ParkedTank>> = validated_parked_tanks(line_key, written_line);
    let destination: Validated<LineDestination> = validated_destination(line_key, written_line);
    let main_label: Validated<Label> = validated_main_label(line_key, written_line);
    let line_only: Validated<Option<LineOnly>> = validated_only(line_key, written_line);
    let ships_by: Validated<Shipping> = validated_shipping(line_key, written_line);
    let factory_name: Validated<String> = validated_factory_name(line_key, written_line);
    sound_unless(
        [
            line_key_faults(line_key),
            faults_of(&steps),
            faults_of(&exits),
            faults_of(&storage),
            faults_of(&parked_tanks),
            faults_of(&destination),
            faults_of(&main_label),
            faults_of(&line_only),
            faults_of(&ships_by),
            vehicle_of_feeding_line(line_key, written_line),
            flows_on_line(line_key, written_line),
            faults_of(&factory_name),
        ]
        .concat(),
    )?;
    let line: Line = Line {
        key: line_key.to_string(),
        name: written_line.name.clone(),
        factory_name: factory_name?,
        steps: steps?,
        exits: exits?,
        storage: storage?,
        main_label: main_label?,
        only: line_only?,
        ships_by: ships_by?,
        group: written_line.group.clone(),
        parked_tanks: parked_tanks?,
        destination: destination?,
    };
    validate_labels_of_line(&line)?;
    Ok(line)
}

/// A check could not name a line keyed `all`: it would apply to every line instead.
fn line_key_faults(line_key: &str) -> Vec<PlacedFault> {
    if line_key == ALL_LINES {
        vec![ConfigurationFault::LineKeyedAll.at(ConfigurationPlace::line(line_key))]
    } else {
        vec![]
    }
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
    all_sound(written_line.steps.iter().enumerate().map(
        |(step_index, written_step): (usize, &WrittenStep)| {
            validate_step(line_key, step_index, written_step)
        },
    ))
}

/// A line need not have a storage.
fn validated_storage(line_key: &str, written_line: &WrittenLine) -> Validated<Option<Storage>> {
    written_line
        .storage
        .as_ref()
        .map(|written_storage: &WrittenStorage| validate_storage(line_key, written_storage))
        .transpose()
}

fn validated_destination(line_key: &str, written_line: &WrittenLine) -> Validated<LineDestination> {
    let keys_given: &str = match (&written_line.feeds, &written_line.ends_at) {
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
            line_key: line_key.to_string(),
            keys_given,
        }
        .at(ConfigurationPlace::line(line_key)),
    ])
}

fn validated_main_label(line_key: &str, written_line: &WrittenLine) -> Validated<Label> {
    written_line
        .main_label
        .as_deref()
        .map(Label::from)
        .filter(|main_label: &Label| !main_label.is_blank())
        .ok_or_else(|| {
            vec![
                ConfigurationFault::LineWithoutMainLabel {
                    line_key: line_key.to_string(),
                }
                .at(ConfigurationPlace::line(line_key).key("main_label")),
            ]
        })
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

/// Which way a line runs is said by its factory.
fn flows_on_line(line_key: &str, written_line: &WrittenLine) -> Vec<PlacedFault> {
    written_line
        .flows
        .iter()
        .map(|flow: &String| {
            ConfigurationFault::FlowsOnLine {
                line_key: line_key.to_string(),
                flow: flow.clone(),
            }
            .at(ConfigurationPlace::line(line_key).key("flows"))
        })
        .collect()
}

/// The vehicle takes work items away at the end of a line, and a line that feeds another has none: its last step leads
/// to the other line.
fn vehicle_of_feeding_line(line_key: &str, written_line: &WrittenLine) -> Vec<PlacedFault> {
    let (Some(target_line_key), None): (&Option<String>, &Option<String>) =
        (&written_line.feeds, &written_line.ends_at)
    else {
        return vec![];
    };
    let line_key: String = line_key.to_string();
    let target_line_key: String = target_line_key.clone();
    let place: ConfigurationPlace = ConfigurationPlace::line(&line_key).key("ships_by");
    match written_line.ships_by.as_deref() {
        Some("train") => vec![
            ConfigurationFault::FeedingLineShipsByTrain {
                line_key,
                target_line_key,
            }
            .at(place),
        ],
        Some("rocket") => vec![
            ConfigurationFault::FeedingLineShipsByRocket {
                line_key,
                target_line_key,
            }
            .at(place),
        ],
        _ => vec![],
    }
}

/// The name as the line writes it, without the spaces around it; whether such a factory exists is not known here.
fn validated_factory_name(line_key: &str, written_line: &WrittenLine) -> Validated<String> {
    written_line
        .factory_name
        .as_deref()
        .map(str::trim)
        .filter(|factory_name: &&str| !factory_name.is_empty())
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

fn validated_exits(line_key: &str, written_line: &WrittenLine) -> Validated<Vec<Exit>> {
    let exits_place: ConfigurationPlace = ConfigurationPlace::line(line_key).key("exits");
    all_sound(written_line.exits.iter().enumerate().map(
        |(exit_index, written_exit): (usize, &WrittenExit)| {
            let label: Label = Label::from(written_exit.label.as_str());
            let named_label: NamedLabel = NamedLabel {
                line_key,
                line_part: "exit",
                list_position: exit_index,
                name: &written_exit.name,
                label: &label,
                configuration_place: exits_place.clone().list_position(exit_index),
            };
            sound_unless(named_label.faults())?;
            Ok(Exit {
                name: written_exit.name.clone(),
                label,
            })
        },
    ))
}

/// The check of the main labels takes any `only` for a restriction, so one that restricts nothing would let two lines take
/// the same work item.
fn validated_only(line_key: &str, written_line: &WrittenLine) -> Validated<Option<LineOnly>> {
    let Some(written_line_only): &Option<WrittenLineOnly> = &written_line.only else {
        return Ok(None);
    };
    let line_only: LineOnly = LineOnly {
        client: written_line_only.client.clone(),
        by_email: written_line_only.by_email,
    };
    if line_only.client.is_none() && line_only.by_email.is_none() {
        return Err(vec![
            ConfigurationFault::OnlyWithoutRestriction {
                line_key: line_key.to_string(),
            }
            .at(ConfigurationPlace::line(line_key).key("only")),
        ]);
    }
    Ok(Some(line_only))
}

fn validated_parked_tanks(
    line_key: &str,
    written_line: &WrittenLine,
) -> Validated<Vec<ParkedTank>> {
    let parked_tanks_place: ConfigurationPlace =
        ConfigurationPlace::line(line_key).key("parked_tanks");
    all_sound(written_line.parked_tanks.iter().enumerate().map(
        |(parked_tank_index, written_parked_tank): (usize, &WrittenParkedTank)| {
            let label: Label = Label::from(written_parked_tank.label.as_str());
            let named_label: NamedLabel = NamedLabel {
                line_key,
                line_part: "parked tank",
                list_position: parked_tank_index,
                name: &written_parked_tank.name,
                label: &label,
                configuration_place: parked_tanks_place.clone().list_position(parked_tank_index),
            };
            sound_unless(named_label.faults())?;
            Ok(ParkedTank {
                name: written_parked_tank.name.clone(),
                label,
            })
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_refused_configuration::RefusedConfiguration;
    use factory_domain::step::StepRequirement;

    use crate::written_floor_configuration::{
        WrittenExit, WrittenLineOnly, WrittenParkedTank, WrittenStep, WrittenStorage,
    };

    fn written_doing_step() -> WrittenStep {
        WrittenStep {
            name: "Doing".to_string(),
            label: "dev::doing".to_string(),
            place_count: 1,
            expected_days: 1.0,
            requires: vec![],
        }
    }

    /// The line that a line under test feeds.
    const FED_LINE_KEY: &str = "support";

    /// A valid line of the factory `Main`: one step, an end, nothing optional.
    fn written_development_line() -> WrittenLine {
        WrittenLine {
            name: "Development".to_string(),
            factory_name: Some("Main".to_string()),
            main_label: Some("cat::dev".to_string()),
            only: None,
            group: None,
            flows: None,
            parked_tanks: vec![],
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
        let written_line: WrittenLine = WrittenLine {
            steps: vec![],
            ..written_development_line()
        };
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutSteps { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    fn place_of_only_fault(written_line: &WrittenLine) -> String {
        let placed_fault: PlacedFault = validated_development(written_line).only_placed_fault();
        placed_fault.configuration_place.to_string()
    }

    #[test]
    fn a_blank_step_name_is_refused_at_the_name() {
        let mut written_line: WrittenLine = written_development_line();
        written_line.steps[0].name = " ".to_string();
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.steps[0].name"
        );
    }

    #[test]
    fn a_blank_step_label_is_refused_at_the_label() {
        let mut written_line: WrittenLine = written_development_line();
        written_line.steps[0].label = String::new();
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.steps[0].label"
        );
    }

    #[test]
    fn a_blank_exit_name_is_refused_at_the_name() {
        let mut written_line: WrittenLine = written_development_line();
        exit_of(&mut written_line).name = String::new();
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.exits[0].name"
        );
    }

    #[test]
    fn a_blank_exit_label_is_refused_at_the_label() {
        let mut written_line: WrittenLine = written_development_line();
        exit_of(&mut written_line).label = " ".to_string();
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.exits[0].label"
        );
    }

    #[test]
    fn a_blank_parked_tank_name_is_refused_at_the_name() {
        let mut written_line: WrittenLine = written_development_line();
        parked_tank_of(&mut written_line).name = " ".to_string();
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.parked_tanks[0].name"
        );
    }

    #[test]
    fn a_blank_parked_tank_label_is_refused_at_the_label() {
        let mut written_line: WrittenLine = written_development_line();
        parked_tank_of(&mut written_line).label = String::new();
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.parked_tanks[0].label"
        );
    }

    const NO_RESTRICTION: WrittenLineOnly = WrittenLineOnly {
        client: None,
        by_email: None,
    };

    #[test]
    fn an_only_that_restricts_nothing_is_refused() {
        let written_line: WrittenLine = WrittenLine {
            only: Some(NO_RESTRICTION),
            ..written_development_line()
        };
        let placed_fault: PlacedFault = validated_development(&written_line).only_placed_fault();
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
        let written_line: WrittenLine = WrittenLine {
            only: Some(WrittenLineOnly {
                by_email: Some(false),
                ..NO_RESTRICTION
            }),
            ..written_development_line()
        };
        assert!(validated_development(&written_line).is_ok());
    }

    #[test]
    fn a_line_keyed_all_is_refused() {
        let placed_fault: PlacedFault =
            validate_line("all", &written_development_line()).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::LineKeyedAll
        ));
        assert_eq!(placed_fault.configuration_place.to_string(), "lines.all");
    }

    #[test]
    fn a_step_without_a_place_is_rejected_naming_it() {
        let written_line: WrittenLine = written_development_line_with_step(WrittenStep {
            place_count: 0,
            ..written_doing_step()
        });
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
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
        let written_line: WrittenLine = written_development_line_with_step(WrittenStep {
            expected_days: 0.0,
            ..written_doing_step()
        });
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::ExpectedDaysNotPositive { .. }
        ));
    }

    #[test]
    fn a_step_with_an_unknown_requirement_is_rejected() {
        let written_line: WrittenLine = written_development_line_with_step(WrittenStep {
            requires: vec!["coffee".to_string()],
            ..written_doing_step()
        });
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownRequirement { .. }
        ));
    }

    #[test]
    fn the_known_requirements_of_a_step_are_accepted() {
        let written_line: WrittenLine = written_development_line_with_step(WrittenStep {
            requires: vec!["merge_request".to_string(), "reviewer".to_string()],
            ..written_doing_step()
        });
        assert_eq!(
            validated_development(&written_line).unwrap().steps[0].requires,
            vec![StepRequirement::MergeRequest, StepRequirement::Reviewer]
        );
    }

    #[test]
    fn a_line_keeps_the_main_label_it_names() {
        assert_eq!(
            validated_development(&written_development_line())
                .unwrap()
                .main_label,
            Label::from("cat::dev")
        );
    }

    #[test]
    fn a_line_without_a_main_label_or_with_a_blank_one_is_refused_at_its_main_label() {
        for main_label in [None, Some(" ".to_string())] {
            let written_line: WrittenLine = WrittenLine {
                main_label,
                ..written_development_line()
            };
            let placed_fault: PlacedFault =
                validated_development(&written_line).only_placed_fault();
            assert_eq!(
                placed_fault.to_string(),
                "lines.development.main_label: line `development` has no main label; write the GitLab label that puts a work item on this line, for example main_label: \"cat::development\""
            );
        }
    }

    #[test]
    fn a_line_stands_in_the_factory_it_names_without_the_spaces_around_the_name() {
        let written_line: WrittenLine = WrittenLine {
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
        let written_line: WrittenLine = WrittenLine {
            factory_name: None,
            ..written_development_line()
        };
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutFactory { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_line_with_a_blank_factory_is_rejected() {
        let written_line: WrittenLine = WrittenLine {
            factory_name: Some(" ".to_string()),
            ..written_development_line()
        };
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineWithoutFactory { .. }
        ));
    }

    #[test]
    fn a_line_that_feeds_another_but_also_ends_is_rejected() {
        let written_line: WrittenLine = WrittenLine {
            feeds: Some(FED_LINE_KEY.to_string()),
            ends_at: Some("released".to_string()),
            ..written_development_line()
        };
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(configuration_fault.to_string().contains("but has both"));
    }

    #[test]
    fn a_line_that_neither_feeds_another_nor_ends_is_rejected() {
        let written_line: WrittenLine = WrittenLine {
            feeds: None,
            ends_at: None,
            ..written_development_line()
        };
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).only_fault();
        assert!(configuration_fault.to_string().contains("but has neither"));
    }

    #[test]
    fn a_line_shipping_by_train_that_feeds_another_is_refused_at_its_vehicle() {
        let mut written_line: WrittenLine = written_development_line();
        LineFault::TrainOnFeedingLine.introduce_in(&mut written_line);
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.ships_by"
        );
    }

    #[test]
    fn a_line_shipping_by_rocket_that_feeds_another_is_refused_at_its_vehicle() {
        let mut written_line: WrittenLine = written_development_line();
        LineFault::RocketOnFeedingLine.introduce_in(&mut written_line);
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.ships_by"
        );
    }

    #[test]
    fn the_message_about_a_rocket_on_a_feeding_line_says_to_leave_the_vehicle_out() {
        let mut written_line: WrittenLine = written_development_line();
        LineFault::RocketOnFeedingLine.introduce_in(&mut written_line);
        let fault_message: String = validated_development(&written_line)
            .only_fault()
            .to_string();
        assert!(
            fault_message.contains("leave `ships_by` out"),
            "{fault_message}"
        );
    }

    #[test]
    fn a_line_that_ends_may_say_that_it_ships_by_rocket() {
        let written_line: WrittenLine = WrittenLine {
            ships_by: Some("rocket".to_string()),
            ..written_development_line()
        };
        assert!(validated_development(&written_line).is_ok());
    }

    #[test]
    fn a_line_saying_which_way_it_flows_is_refused_at_its_flows() {
        let mut written_line: WrittenLine = written_development_line();
        LineFault::FlowsOnLine.introduce_in(&mut written_line);
        assert_eq!(
            place_of_only_fault(&written_line),
            "lines.development.flows"
        );
    }

    #[test]
    fn a_line_saying_which_way_it_flows_is_told_to_write_it_on_its_factory() {
        let written_line: WrittenLine = WrittenLine {
            flows: Some("up".to_string()),
            ..written_development_line()
        };
        let fault_message: String = validated_development(&written_line)
            .only_fault()
            .to_string();
        assert!(
            fault_message.contains("write `flows: up` on its factory"),
            "{fault_message}"
        );
    }

    /// Everything that can be wrong with one line, in the order it is looked for.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum LineFault {
        NoStep,
        StepWithoutName,
        StepWithoutLabel,
        NoPlace,
        NoExpectedDays,
        UnknownRequirement,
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
        UnknownShipping,
        TrainOnFeedingLine,
        RocketOnFeedingLine,
        FlowsOnLine,
        NoFactory,
        LabelUsedTwice,
    }

    const LINE_FAULTS_IN_ORDER: [LineFault; 23] = [
        LineFault::NoStep,
        LineFault::StepWithoutName,
        LineFault::StepWithoutLabel,
        LineFault::NoPlace,
        LineFault::NoExpectedDays,
        LineFault::UnknownRequirement,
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
        LineFault::UnknownShipping,
        LineFault::TrainOnFeedingLine,
        LineFault::RocketOnFeedingLine,
        LineFault::FlowsOnLine,
        LineFault::NoFactory,
        LineFault::LabelUsedTwice,
    ];

    impl LineFault {
        fn introduce_in(self, written_line: &mut WrittenLine) {
            match self {
                Self::NoStep => written_line.steps.clear(),
                Self::StepWithoutName => written_line.steps[0].name = String::new(),
                Self::StepWithoutLabel => written_line.steps[0].label = String::new(),
                Self::NoPlace => written_line.steps[0].place_count = 0,
                Self::NoExpectedDays => written_line.steps[0].expected_days = 0.0,
                Self::UnknownRequirement => {
                    written_line.steps[0].requires = vec!["coffee".to_string()];
                }
                Self::ExitWithoutName => exit_of(written_line).name = String::new(),
                Self::ExitWithoutLabel => exit_of(written_line).label = String::new(),
                Self::StorageWithoutName => storage_of(written_line).name = String::new(),
                Self::StorageWithoutCapacity => storage_of(written_line).capacity = Some(0),
                Self::EmptyPriorityPrefix => {
                    storage_of(written_line).priority_prefix = Some(String::new());
                }
                Self::ParkedTankWithoutName => {
                    parked_tank_of(written_line).name = String::new();
                }
                Self::ParkedTankWithoutLabel => {
                    parked_tank_of(written_line).label = String::new();
                }
                Self::TwoDestinations => {
                    written_line.feeds = Some(FED_LINE_KEY.to_string());
                    written_line.ends_at = Some("released".to_string());
                }
                Self::NoDestination => {
                    written_line.feeds = None;
                    written_line.ends_at = None;
                }
                Self::NoMainLabel => written_line.main_label = None,
                Self::EmptyOnly => written_line.only = Some(NO_RESTRICTION),
                Self::UnknownShipping => written_line.ships_by = Some("boat".to_string()),
                Self::TrainOnFeedingLine => {
                    written_line.ships_by = Some("train".to_string());
                    written_line.feeds = Some(FED_LINE_KEY.to_string());
                    written_line.ends_at = None;
                }
                Self::RocketOnFeedingLine => {
                    written_line.ships_by = Some("rocket".to_string());
                    written_line.feeds = Some(FED_LINE_KEY.to_string());
                    written_line.ends_at = None;
                }
                Self::FlowsOnLine => written_line.flows = Some("up".to_string()),
                Self::NoFactory => written_line.factory_name = None,
                Self::LabelUsedTwice => exit_of(written_line).label = "dev::doing".to_string(),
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
                ConfigurationFault::UnknownRequirement { .. } => Self::UnknownRequirement,
                ConfigurationFault::StorageWithoutName { .. } => Self::StorageWithoutName,
                ConfigurationFault::StorageCapacityZero { .. } => Self::StorageWithoutCapacity,
                ConfigurationFault::StoragePriorityPrefixEmpty { .. } => Self::EmptyPriorityPrefix,
                ConfigurationFault::LineDestination {
                    keys_given: "both", ..
                } => Self::TwoDestinations,
                ConfigurationFault::LineDestination { .. } => Self::NoDestination,
                ConfigurationFault::LineWithoutMainLabel { .. } => Self::NoMainLabel,
                ConfigurationFault::OnlyWithoutRestriction { .. } => Self::EmptyOnly,
                ConfigurationFault::UnknownShipping { .. } => Self::UnknownShipping,
                ConfigurationFault::FeedingLineShipsByTrain { .. } => Self::TrainOnFeedingLine,
                ConfigurationFault::FeedingLineShipsByRocket { .. } => Self::RocketOnFeedingLine,
                ConfigurationFault::FlowsOnLine { .. } => Self::FlowsOnLine,
                ConfigurationFault::LineWithoutFactory { .. } => Self::NoFactory,
                ConfigurationFault::DuplicateLabel { .. } => Self::LabelUsedTwice,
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

    /// The first exit of the line, a valid one being added when it has none.
    fn exit_of(written_line: &mut WrittenLine) -> &mut WrittenExit {
        if written_line.exits.is_empty() {
            written_line.exits.push(WrittenExit {
                name: "Dropped".to_string(),
                label: "dev::dropped".to_string(),
            });
        }
        &mut written_line.exits[0]
    }

    /// The first parked tank of the line, a valid one being added when it has none.
    fn parked_tank_of(written_line: &mut WrittenLine) -> &mut WrittenParkedTank {
        if written_line.parked_tanks.is_empty() {
            written_line.parked_tanks.push(WrittenParkedTank {
                name: "On hold".to_string(),
                label: "dev::on-hold".to_string(),
            });
        }
        &mut written_line.parked_tanks[0]
    }

    #[test]
    fn of_two_faults_of_a_line_the_first_looked_for_is_reported_first() {
        for (fault_index, earlier_fault) in LINE_FAULTS_IN_ORDER.into_iter().enumerate() {
            for later_fault in &LINE_FAULTS_IN_ORDER[fault_index + 1..] {
                let mut written_line: WrittenLine = written_development_line();
                // The later fault first: when both set the same key, the earlier one stays.
                later_fault.introduce_in(&mut written_line);
                earlier_fault.introduce_in(&mut written_line);
                let configuration_fault: ConfigurationFault =
                    validated_development(&written_line).first_fault();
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
        let written_line: WrittenLine = WrittenLine {
            steps: vec![
                WrittenStep {
                    requires: vec!["coffee".to_string()],
                    ..written_doing_step()
                },
                WrittenStep {
                    place_count: 0,
                    ..written_doing_step()
                },
            ],
            ..written_development_line()
        };
        let configuration_fault: ConfigurationFault =
            validated_development(&written_line).first_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownRequirement { .. }
        ));
    }
}
