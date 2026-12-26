use std::collections::HashMap;

use factory_domain::label::Label;
use factory_domain::line::Line;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, sound_unless};

/// One use of a label by a line, for a step, an exit, the storage or a parked tank.
struct LabelUse<'a> {
    label: &'a Label,
    /// For the error message, for example "step `Review` of line `development`".
    description: String,
    /// The step, exit, storage or parked tank carrying the label.
    configuration_place: ConfigurationPlace,
    line: &'a Line,
}

/// A step, exit, storage or parked label belongs to one line, unless the lines sharing it are told apart
/// (`may_share_label`). Each use of a label is compared with the last one before it.
pub fn validate_labels(lines: &[Line]) -> Validated<()> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    let mut last_label_uses: HashMap<&Label, LabelUse> = HashMap::new();
    for label_use in lines.iter().flat_map(label_uses) {
        if let Some(earlier_use) = last_label_uses.get(label_use.label)
            && !may_share_label(earlier_use.line, label_use.line)
        {
            placed_faults.push(
                ConfigurationFault::DuplicateLabel {
                    label: label_use.label.clone(),
                    first_use: earlier_use.description.clone(),
                    second_use: label_use.description.clone(),
                }
                .at(label_use.configuration_place.clone().key("label")),
            );
        }
        last_label_uses.insert(label_use.label, label_use);
    }
    sound_unless(placed_faults)
}

/// Every use of a label by the line: its steps, then its exits, its storage and its parked tanks.
fn label_uses(line: &Line) -> Vec<LabelUse<'_>> {
    [
        step_label_uses(line),
        exit_label_uses(line),
        storage_label_uses(line),
        parked_tank_label_uses(line),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn step_label_uses(line: &Line) -> Vec<LabelUse<'_>> {
    line.steps
        .iter()
        .enumerate()
        .map(|(step_index, step)| LabelUse {
            label: &step.label,
            description: format!("step `{}` of line `{}`", step.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key)
                .key("steps")
                .list_position(step_index),
            line,
        })
        .collect()
}

fn exit_label_uses(line: &Line) -> Vec<LabelUse<'_>> {
    line.exits
        .iter()
        .enumerate()
        .map(|(exit_index, exit)| LabelUse {
            label: &exit.label,
            description: format!("exit `{}` of line `{}`", exit.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key)
                .key("exits")
                .list_position(exit_index),
            line,
        })
        .collect()
}

/// None for a line without a storage.
fn storage_label_uses(line: &Line) -> Vec<LabelUse<'_>> {
    line.storage
        .iter()
        .map(|storage| LabelUse {
            label: &storage.label,
            description: format!("storage `{}` of line `{}`", storage.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key).key("storage"),
            line,
        })
        .collect()
}

fn parked_tank_label_uses(line: &Line) -> Vec<LabelUse<'_>> {
    line.parked
        .iter()
        .enumerate()
        .map(|(parked_tank_index, parked_tank)| LabelUse {
            label: &parked_tank.label,
            description: format!("parked tank `{}` of line `{}`", parked_tank.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key)
                .key("parked")
                .list_position(parked_tank_index),
            line,
        })
        .collect()
}

/// A later line may reuse a label of an earlier one that is only for some work items (it has an `only`), and takes
/// what that one leaves. Two lines naming different categories may share a label too: the category of the work item
/// says which one holds it.
fn may_share_label(earlier_line: &Line, later_line: &Line) -> bool {
    if earlier_line.key == later_line.key {
        return false;
    }
    if earlier_line.only.is_some() {
        return true;
    }
    match (&earlier_line.category, &later_line.category) {
        (Some(earlier_category), Some(later_category)) => earlier_category != later_category,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_line::{LineBuilder, line};
    use crate::test_refused_configuration::RefusedConfiguration;
    use crate::validated::faults_of;
    use factory_domain::line::LineOnly;

    #[test]
    fn lines_with_distinct_labels_are_accepted() {
        assert!(
            validate_labels(&[
                line("a")
                    .with_step_label("a::one")
                    .with_exit_label("a::out"),
                line("b")
                    .with_step_label("b::one")
                    .with_exit_label("b::out")
            ])
            .is_ok()
        );
    }

    #[test]
    fn a_label_on_two_lines_is_rejected_naming_both() {
        let configuration_fault: ConfigurationFault = validate_labels(&[
            line("a")
                .with_step_label("x::one")
                .with_exit_label("a::out"),
            line("b")
                .with_step_label("x::one")
                .with_exit_label("b::out"),
        ])
        .only_fault();
        assert!(configuration_fault.to_string().contains("`x::one`"));
        assert!(configuration_fault.to_string().contains("line `b`"));
    }

    #[test]
    fn a_label_shared_by_lines_naming_different_categories_is_accepted() {
        // A support request waiting for a release carries a step of the development line.
        let dev: Line = line("dev")
            .with_step_label("dev::go-prod")
            .with_exit_label("dev::out")
            .in_category("cat::dev");
        let support: Line = line("support")
            .with_step_label("dev::go-prod")
            .with_exit_label("support::out")
            .in_category("cat::support");
        assert!(validate_labels(&[dev, support]).is_ok());
    }

    #[test]
    fn a_label_shared_with_a_line_naming_no_category_is_rejected() {
        let dev: Line = line("dev")
            .with_step_label("dev::go-prod")
            .with_exit_label("dev::out")
            .in_category("cat::dev");
        let any: Line = line("any")
            .with_step_label("dev::go-prod")
            .with_exit_label("any::out");
        for lines in [[dev.clone(), any.clone()], [any, dev]] {
            let configuration_fault: ConfigurationFault = validate_labels(&lines).only_fault();
            assert!(matches!(
                configuration_fault,
                ConfigurationFault::DuplicateLabel { .. }
            ));
        }
    }

    #[test]
    fn a_label_shared_by_lines_of_one_category_that_both_take_everything_is_rejected() {
        let first: Line = line("a")
            .with_step_label("dev::go-prod")
            .with_exit_label("a::out")
            .in_category("cat::dev");
        let second: Line = line("b")
            .with_step_label("dev::go-prod")
            .with_exit_label("b::out")
            .in_category("cat::dev");
        let configuration_fault: ConfigurationFault =
            validate_labels(&[first, second]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateLabel { .. }
        ));
    }

    #[test]
    fn a_label_of_a_step_that_is_also_an_exit_is_rejected() {
        let configuration_fault: ConfigurationFault = validate_labels(&[line("a")
            .with_step_label("a::one")
            .with_exit_label("a::one")])
        .only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateLabel { .. }
        ));
    }

    #[test]
    fn a_label_of_a_storage_that_is_also_a_step_is_rejected_naming_both() {
        let configuration_fault: ConfigurationFault = validate_labels(&[
            line("a")
                .with_step_label("a::one")
                .with_storage_label("b::one"),
            line("b").with_step_label("b::one"),
        ])
        .only_fault();
        let error_message: String = configuration_fault.to_string();
        assert!(error_message.contains("storage `Backlog` of line `a`"));
        assert!(error_message.contains("step `Step` of line `b`"));
    }

    const SHARED_LABEL: &str = "shared::label";

    /// What decides whether a line may share a label: its category, and whether it has an `only`.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct LineSharingLabel {
        category: Option<&'static str>,
        has_only: bool,
    }

    const PLAIN: LineSharingLabel = LineSharingLabel {
        category: None,
        has_only: false,
    };
    const ONLY: LineSharingLabel = LineSharingLabel {
        category: None,
        has_only: true,
    };
    const DEV: LineSharingLabel = LineSharingLabel {
        category: Some("cat::dev"),
        has_only: false,
    };
    const DEV_ONLY: LineSharingLabel = LineSharingLabel {
        category: Some("cat::dev"),
        has_only: true,
    };
    const SUPPORT: LineSharingLabel = LineSharingLabel {
        category: Some("cat::support"),
        has_only: false,
    };
    const SUPPORT_ONLY: LineSharingLabel = LineSharingLabel {
        category: Some("cat::support"),
        has_only: true,
    };
    const EVERY_LINE_SHARING_LABEL: [LineSharingLabel; 6] =
        [PLAIN, ONLY, DEV, DEV_ONLY, SUPPORT, SUPPORT_ONLY];

    impl LineSharingLabel {
        fn with_key(self, key: &str) -> Line {
            let mut line: Line = line(key)
                .with_step_label(SHARED_LABEL)
                .with_exit_label(&format!("{key}::out"));
            line.category = self.category.map(Label::from);
            line.only = self.has_only.then_some(LineOnly {
                client: None,
                by_email: Some(true),
                no_other_category: false,
            });
            line
        }
    }

    fn two_lines_may_share(
        earlier_line_sharing_label: LineSharingLabel,
        later_line_sharing_label: LineSharingLabel,
    ) -> bool {
        validate_labels(&[
            earlier_line_sharing_label.with_key("a"),
            later_line_sharing_label.with_key("b"),
        ])
        .is_ok()
    }

    #[test]
    fn two_lines_share_a_label_only_when_the_earlier_has_an_only_or_their_categories_differ() {
        // One row per earlier line; the later lines it may share a label with.
        let later_lines_accepted: [(LineSharingLabel, &[LineSharingLabel]); 6] = [
            (PLAIN, &[]),
            (ONLY, &EVERY_LINE_SHARING_LABEL),
            (DEV, &[SUPPORT, SUPPORT_ONLY]),
            (DEV_ONLY, &EVERY_LINE_SHARING_LABEL),
            (SUPPORT, &[DEV, DEV_ONLY]),
            (SUPPORT_ONLY, &EVERY_LINE_SHARING_LABEL),
        ];
        for (earlier, accepted) in later_lines_accepted {
            for later in EVERY_LINE_SHARING_LABEL {
                assert_eq!(
                    two_lines_may_share(earlier, later),
                    accepted.contains(&later),
                    "earlier {earlier:?}, later {later:?}"
                );
            }
        }
    }

    // Recorded as the code behaves today, which is probably a fault: only the last earlier use of a label is compared, so the first and third lines may clash unnoticed.
    #[test]
    fn among_three_lines_sharing_a_label_the_third_is_not_compared_with_the_first() {
        for first in EVERY_LINE_SHARING_LABEL {
            for second in EVERY_LINE_SHARING_LABEL {
                for third in EVERY_LINE_SHARING_LABEL {
                    let lines: [Line; 3] = [
                        first.with_key("a"),
                        second.with_key("b"),
                        third.with_key("c"),
                    ];
                    assert_eq!(
                        validate_labels(&lines).is_ok(),
                        two_lines_may_share(first, second) && two_lines_may_share(second, third),
                        "first {first:?}, second {second:?}, third {third:?}"
                    );
                }
            }
        }
    }

    // Recorded as the code behaves today, which is probably a fault: only the last earlier use of a label is compared, so the first and third lines may clash unnoticed.
    #[test]
    fn a_clash_between_the_first_and_the_third_line_is_accepted_behind_a_second_with_an_only() {
        assert!(!two_lines_may_share(DEV, PLAIN));
        let lines: [Line; 3] = [
            DEV.with_key("a"),
            SUPPORT_ONLY.with_key("b"),
            PLAIN.with_key("c"),
        ];
        assert!(validate_labels(&lines).is_ok());
    }

    #[test]
    fn a_line_between_two_others_that_does_not_carry_their_label_changes_nothing() {
        for first in EVERY_LINE_SHARING_LABEL {
            for third in EVERY_LINE_SHARING_LABEL {
                let lines: [Line; 3] = [
                    first.with_key("a"),
                    line("b")
                        .with_step_label("b::one")
                        .with_exit_label("b::out"),
                    third.with_key("c"),
                ];
                assert_eq!(
                    validate_labels(&lines).is_ok(),
                    two_lines_may_share(first, third),
                    "first {first:?}, third {third:?}"
                );
            }
        }
    }

    #[test]
    fn a_label_used_twice_on_one_line_is_rejected_even_when_the_line_has_an_only() {
        let mut line: Line = DEV_ONLY.with_key("a");
        line.exits[0].label = Label::from(SHARED_LABEL);
        assert!(validate_labels(&[line]).is_err());
    }

    #[test]
    fn every_line_clashing_with_the_one_before_it_is_reported_in_file_order() {
        let lines: [Line; 3] = [
            PLAIN.with_key("a"),
            PLAIN.with_key("b"),
            PLAIN.with_key("c"),
        ];
        let messages: Vec<String> = faults_of(&validate_labels(&lines))
            .iter()
            .map(|placed_fault| placed_fault.configuration_fault.to_string())
            .collect();
        assert_eq!(
            messages,
            [
                "label `shared::label` is used twice: by step `Step` of line `a` and by step `Step` of line `b`; labels must be unique",
                "label `shared::label` is used twice: by step `Step` of line `b` and by step `Step` of line `c`; labels must be unique",
            ]
        );
    }
}
