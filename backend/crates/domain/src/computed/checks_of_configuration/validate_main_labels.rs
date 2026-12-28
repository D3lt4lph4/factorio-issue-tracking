use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::computed::floor_plan::line_plan::LinePlan;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// Lines may have the same main label as long as no work item can be on two of them. Every line is compared with all
/// those before it.
pub fn validate_main_labels(lines: &[LinePlan]) -> Validated<()> {
    let placed_faults: Vec<PlacedFault> = lines
        .iter()
        .enumerate()
        .flat_map(|(line_index, later_line): (usize, &LinePlan)| {
            lines[..line_index]
                .iter()
                .filter_map(|earlier_line: &LinePlan| clash_of_lines(earlier_line, later_line))
        })
        .collect();
    sound_unless(placed_faults)
}

/// `None` when no work item can be on both lines. A line without a restriction takes what the restricted ones leave.
fn clash_of_lines(earlier_line: &LinePlan, later_line: &LinePlan) -> Option<PlacedFault> {
    if earlier_line.main_label != later_line.main_label {
        return None;
    }
    let later_line_place: ConfigurationPlace = ConfigurationPlace::line(&later_line.key);
    match (&earlier_line.only, &later_line.only) {
        (None, None) => Some(
            ConfigurationFault::TwoUnrestrictedLinesOfMainLabel {
                main_label: later_line.main_label.clone(),
                earlier_line_key: earlier_line.key.clone(),
                later_line_key: later_line.key.clone(),
            }
            .at(later_line_place.key("main_label")),
        ),
        (Some(earlier_line_only), Some(later_line_only))
            if can_take_the_same_work_item(earlier_line_only, later_line_only) =>
        {
            Some(
                ConfigurationFault::OverlappingRestrictionsOfMainLabel {
                    main_label: later_line.main_label.clone(),
                    earlier_line_key: earlier_line.key.clone(),
                    later_line_key: later_line.key.clone(),
                }
                .at(later_line_place.key("only")),
            )
        }
        _ => None,
    }
}

/// A work item has at most one client, and was created by e-mail or was not.
fn can_take_the_same_work_item(line_only: &LineOnly, other_line_only: &LineOnly) -> bool {
    let clients_differ: bool = line_only.client.is_some()
        && other_line_only.client.is_some()
        && line_only.client != other_line_only.client;
    let one_takes_emails_and_the_other_does_not: bool = matches!(
        (line_only.by_email, other_line_only.by_email),
        (Some(true), Some(false)) | (Some(false), Some(true))
    );
    !clients_differ && !one_takes_emails_and_the_other_does_not
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_line::{LineBuilder, line};
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;
    use crate::computed::checks_of_configuration::validated::faults_of;

    /// A line of the main label `cat::support`, restricted or not.
    fn support_line(key: &str, only: Option<LineOnly>) -> LinePlan {
        LinePlan {
            only,
            ..line(key).of_main_label("cat::support")
        }
    }

    fn only_for(client_key: Option<&str>, by_email: Option<bool>) -> LineOnly {
        LineOnly {
            client: client_key.map(str::to_string),
            by_email,
        }
    }

    fn two_lines_only_for(line_only: LineOnly, other_line_only: LineOnly) -> Validated<()> {
        validate_main_labels(&[
            support_line("a", Some(line_only)),
            support_line("b", Some(other_line_only)),
        ])
    }

    fn logged_faults(lines: &[LinePlan]) -> Vec<String> {
        faults_of(&validate_main_labels(lines))
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn lines_with_different_main_labels_are_accepted() {
        assert!(
            validate_main_labels(&[
                line("dev").of_main_label("cat::dev"),
                line("support").of_main_label("cat::support"),
            ])
            .is_ok()
        );
    }

    #[test]
    fn lines_with_different_main_labels_may_share_every_other_label() {
        let dev_line: LinePlan = line("dev")
            .of_main_label("cat::dev")
            .with_step_label("shared::doing")
            .with_exit_label("shared::dropped");
        let support_line: LinePlan = line("support")
            .of_main_label("cat::support")
            .with_step_label("shared::doing")
            .with_exit_label("shared::dropped");
        assert!(validate_main_labels(&[dev_line, support_line]).is_ok());
    }

    #[test]
    fn two_unrestricted_lines_of_a_main_label_are_refused_at_the_later_one() {
        assert_eq!(
            logged_faults(&[support_line("a", None), support_line("b", None)]),
            [
                "lines.b.main_label: lines `a` and `b` both have the main label `cat::support` and no `only`, so a work item could be on either; restrict one of them with `only`, or give it another main label"
            ]
        );
    }

    #[test]
    fn two_lines_whose_restrictions_overlap_are_refused_at_the_later_one() {
        assert_eq!(
            logged_faults(&[
                support_line("a", Some(only_for(Some("haropa"), None))),
                support_line("b", Some(only_for(Some("haropa"), Some(true)))),
            ]),
            [
                "lines.b.only: lines `a` and `b` both have the main label `cat::support`, and what they are `only` for can be the same work item; let them name different clients, or write by_email: true on one and by_email: false on the other"
            ]
        );
    }

    #[test]
    fn an_unrestricted_line_may_stand_beside_a_restricted_one_in_either_order() {
        let restricted_line: LinePlan = support_line("a", Some(only_for(Some("haropa"), None)));
        let unrestricted_line: LinePlan = support_line("b", None);
        for lines in [
            [restricted_line.clone(), unrestricted_line.clone()],
            [unrestricted_line, restricted_line],
        ] {
            assert!(validate_main_labels(&lines).is_ok());
        }
    }

    #[test]
    fn a_line_for_emails_and_one_for_the_rest_never_take_the_same_work_item() {
        assert!(
            two_lines_only_for(only_for(None, Some(true)), only_for(None, Some(false))).is_ok()
        );
    }

    #[test]
    fn lines_for_different_clients_never_take_the_same_work_item() {
        assert!(
            two_lines_only_for(
                only_for(Some("haropa"), Some(true)),
                only_for(Some("rouen"), Some(true))
            )
            .is_ok()
        );
    }

    #[test]
    fn a_line_for_a_client_and_one_for_emails_can_take_the_same_work_item() {
        assert!(matches!(
            two_lines_only_for(only_for(Some("haropa"), None), only_for(None, Some(true)))
                .only_fault(),
            ConfigurationFault::OverlappingRestrictionsOfMainLabel { .. }
        ));
    }

    #[test]
    fn a_first_and_a_third_unrestricted_line_clash_behind_a_restricted_second() {
        let lines: [LinePlan; 3] = [
            support_line("a", None),
            support_line("b", Some(only_for(Some("haropa"), None))),
            support_line("c", None),
        ];
        let placed_fault: PlacedFault = validate_main_labels(&lines).only_placed_fault();
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.c.main_label"
        );
        let fault_message: String = placed_fault.configuration_fault.to_string();
        assert!(
            fault_message.contains("lines `a` and `c`"),
            "{fault_message}"
        );
    }

    #[test]
    fn a_first_and_a_third_restricted_line_clash_behind_a_second_that_overlaps_neither() {
        let lines: [LinePlan; 3] = [
            support_line("a", Some(only_for(Some("haropa"), None))),
            support_line("b", Some(only_for(Some("rouen"), None))),
            support_line("c", Some(only_for(Some("haropa"), Some(true)))),
        ];
        let placed_fault: PlacedFault = validate_main_labels(&lines).only_placed_fault();
        assert_eq!(placed_fault.configuration_place.to_string(), "lines.c.only");
    }

    #[test]
    fn every_clashing_pair_is_refused() {
        let fault_places: Vec<String> = faults_of(&validate_main_labels(&[
            support_line("a", None),
            support_line("b", None),
            support_line("c", None),
        ]))
        .iter()
        .map(|placed_fault: &PlacedFault| placed_fault.configuration_place.to_string())
        .collect();
        assert_eq!(
            fault_places,
            [
                "lines.b.main_label",
                "lines.c.main_label",
                "lines.c.main_label"
            ]
        );
    }
}
