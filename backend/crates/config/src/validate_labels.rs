use std::collections::HashMap;

use factory_domain::line::Line;

use crate::error::ConfigError;

/// A step, exit, storage or parked label belongs to one line, unless the lines sharing it are told apart: a later line may
/// reuse a label of an earlier one that is only for some work items (it has an `only`), and takes what that one leaves;
/// two lines naming different categories may share a label, the category of the work item says which one holds it.
pub fn validate_labels(lines: &[Line]) -> Result<(), ConfigError> {
    // For each label, who used it last: its description, its line, and whether that line takes every work item.
    let mut seen: HashMap<&str, (String, &Line, bool)> = HashMap::new();
    for line in lines {
        let owners = line
            .steps
            .iter()
            .map(|step| {
                (
                    step.label.as_str(),
                    format!("step `{}` of line `{}`", step.name, line.key),
                )
            })
            .chain(line.exits.iter().map(|exit| {
                (
                    exit.label.as_str(),
                    format!("exit `{}` of line `{}`", exit.name, line.key),
                )
            }))
            .chain(line.storage.iter().map(|storage| {
                (
                    storage.label.as_str(),
                    format!("storage `{}` of line `{}`", storage.name, line.key),
                )
            }))
            .chain(line.parked.iter().map(|parked| {
                (
                    parked.label.as_str(),
                    format!("parked tank `{}` of line `{}`", parked.name, line.key),
                )
            }));
        for (label, owner) in owners {
            let takes_all = line.only.is_none();
            if let Some((first, first_line, first_takes_all)) =
                seen.insert(label, (owner.clone(), line, takes_all))
                && (first_line.key == line.key
                    || (first_takes_all
                        && (first_line.category.is_none()
                            || line.category.is_none()
                            || first_line.category == line.category)))
            {
                return Err(ConfigError::DuplicateLabel {
                    label: label.to_string(),
                    first,
                    second: owner,
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_domain::line::{Exit, LineDestination, LineOnly};
    use factory_domain::step::Step;
    use factory_domain::storage::Storage;

    fn line(key: &str, step_label: &str, exit_label: &str) -> Line {
        Line {
            key: key.to_string(),
            name: key.to_string(),
            steps: vec![Step {
                name: "Step".to_string(),
                label: step_label.to_string(),
                places: 1,
                expected_days: 1.0,
                requires: vec![],
            }],
            exits: vec![Exit {
                name: "Exit".to_string(),
                label: exit_label.to_string(),
            }],
            storage: None,
            category: None,
            only: None,
            group: None,
            flows: factory_domain::line::ColumnFlow::Down,
            parked: vec![],
            ships_by: factory_domain::line::Shipping::Rocket,
            destination: LineDestination::EndsAt {
                state: "done".to_string(),
            },
        }
    }

    #[test]
    fn distinct_labels_are_accepted() {
        assert!(
            validate_labels(&[line("a", "a::one", "a::out"), line("b", "b::one", "b::out")])
                .is_ok()
        );
    }

    #[test]
    fn duplicate_between_two_lines_is_rejected() {
        let error =
            validate_labels(&[line("a", "x::one", "a::out"), line("b", "x::one", "b::out")])
                .unwrap_err();
        assert!(error.to_string().contains("`x::one`"));
        assert!(error.to_string().contains("line `b`"));
    }

    fn of_category(mut line: Line, category: &str) -> Line {
        line.category = Some(category.to_string());
        line
    }

    #[test]
    fn a_label_shared_by_lines_naming_different_categories_is_accepted() {
        // A support request waiting for a release carries a step of the development line.
        let dev = of_category(line("dev", "dev::go-prod", "dev::out"), "cat::dev");
        let support = of_category(
            line("support", "dev::go-prod", "support::out"),
            "cat::support",
        );
        assert!(validate_labels(&[dev, support]).is_ok());
    }

    #[test]
    fn a_label_shared_with_a_line_naming_no_category_is_rejected() {
        let dev = of_category(line("dev", "dev::go-prod", "dev::out"), "cat::dev");
        let any = line("any", "dev::go-prod", "any::out");
        for lines in [[dev.clone(), any.clone()], [any, dev]] {
            let error = validate_labels(&lines).unwrap_err();
            assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
        }
    }

    #[test]
    fn a_label_shared_by_lines_naming_the_same_category_and_taking_everything_is_rejected() {
        let first = of_category(line("a", "dev::go-prod", "a::out"), "cat::dev");
        let second = of_category(line("b", "dev::go-prod", "b::out"), "cat::dev");
        let error = validate_labels(&[first, second]).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
    }

    #[test]
    fn duplicate_between_step_and_exit_is_rejected() {
        let error = validate_labels(&[line("a", "a::one", "a::one")]).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
    }

    #[test]
    fn duplicate_between_storage_and_step_is_rejected() {
        let mut first = line("a", "a::one", "a::out");
        let second = line("b", "b::one", "b::out");
        first.storage = Some(Storage {
            name: "Backlog".to_string(),
            label: "b::one".to_string(),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        });
        let error = validate_labels(&[first, second]).unwrap_err();
        assert!(error.to_string().contains("storage `Backlog` of line `a`"));
        assert!(error.to_string().contains("step `Step` of line `b`"));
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
            let mut line = line(key, SHARED_LABEL, &format!("{key}::out"));
            line.category = self.category.map(str::to_string);
            line.only = self.has_only.then_some(LineOnly {
                client: None,
                by_email: Some(true),
                no_other_category: false,
            });
            line
        }
    }

    fn two_lines_may_share(earlier: LineSharingLabel, later: LineSharingLabel) -> bool {
        validate_labels(&[earlier.with_key("a"), later.with_key("b")]).is_ok()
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

    // pinned as is; possibly a fault, see audit "Could not judge" 1
    #[test]
    fn among_three_lines_sharing_a_label_the_first_and_the_third_are_not_compared() {
        for first in EVERY_LINE_SHARING_LABEL {
            for second in EVERY_LINE_SHARING_LABEL {
                for third in EVERY_LINE_SHARING_LABEL {
                    let lines = [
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

    // pinned as is; possibly a fault, see audit "Could not judge" 1
    #[test]
    fn a_clash_between_the_first_and_the_third_line_is_accepted_behind_a_second_with_an_only() {
        assert!(!two_lines_may_share(DEV, PLAIN));
        let lines = [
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
                let lines = [
                    first.with_key("a"),
                    line("b", "b::one", "b::out"),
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
        let mut line = DEV_ONLY.with_key("a");
        line.exits[0].label = SHARED_LABEL.to_string();
        assert!(validate_labels(&[line]).is_err());
    }

    #[test]
    fn the_first_clash_in_file_order_is_the_one_reported() {
        let lines = [
            PLAIN.with_key("a"),
            PLAIN.with_key("b"),
            PLAIN.with_key("c"),
        ];
        assert_eq!(
            validate_labels(&lines).unwrap_err().to_string(),
            "label `shared::label` is used twice: by step `Step` of line `a` and by step `Step` of line `b`; labels must be unique"
        );
    }
}
