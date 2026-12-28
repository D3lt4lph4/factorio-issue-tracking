//! The main label that decides the line of a work item: the only one it carries, or the one that wins over the others.

use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::label::Label;

use crate::no_line_reason::NoLineReason;

pub fn chosen_main_label<'a>(
    floor_configuration: &'a FloorConfiguration,
    work_item: &WorkItem,
) -> Result<&'a Label, NoLineReason> {
    let carried_main_labels: Vec<&Label> =
        carried_main_labels(&floor_configuration.lines, work_item);
    match carried_main_labels.as_slice() {
        [] => Err(NoLineReason::NoMainLabel),
        [only_main_label] => Ok(only_main_label),
        _ => winning_main_label(
            &floor_configuration.main_label_priority,
            &carried_main_labels,
        )
        .ok_or_else(|| NoLineReason::MainLabelsWithoutPriority {
            main_labels: carried_main_labels.into_iter().cloned().collect(),
        }),
    }
}

/// Each once, in the order of the lines.
fn carried_main_labels<'a>(lines: &'a [Line], work_item: &WorkItem) -> Vec<&'a Label> {
    let mut carried_main_labels: Vec<&Label> = vec![];
    for line in lines {
        if work_item.labels.contains(&line.main_label)
            && !carried_main_labels.contains(&&line.main_label)
        {
            carried_main_labels.push(&line.main_label);
        }
    }
    carried_main_labels
}

/// `None` as soon as one of them is not listed: no order is known between it and the others.
fn winning_main_label<'a>(
    main_label_priority: &'a [Label],
    carried_main_labels: &[&Label],
) -> Option<&'a Label> {
    let every_one_is_listed: bool = carried_main_labels
        .iter()
        .all(|main_label: &&Label| main_label_priority.contains(main_label));
    if !every_one_is_listed {
        return None;
    }
    main_label_priority
        .iter()
        .find(|main_label: &&Label| carried_main_labels.contains(main_label))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// Lines of the main labels `cat::spec`, `cat::dev` and `kind::bug`; `cat::dev` wins over `cat::spec`, and
    /// `kind::bug` is not in the priority.
    fn floor_configuration_ordering_dev_before_spec() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec").of_main_label("cat::spec"),
            line("dev").of_main_label("cat::dev"),
            line("bugs").of_main_label("kind::bug"),
        ])
        .with_main_label_priority(&["cat::dev", "cat::spec"])
    }

    fn main_label_chosen_among(labels: &[&str]) -> Result<Label, NoLineReason> {
        chosen_main_label(
            &floor_configuration_ordering_dev_before_spec(),
            &any_work_item().labelled(labels),
        )
        .cloned()
    }

    #[test]
    fn the_only_main_label_of_a_work_item_is_chosen_whether_it_is_in_the_priority_or_not() {
        for main_label in ["cat::spec", "kind::bug"] {
            assert_eq!(
                main_label_chosen_among(&["unrelated", main_label]),
                Ok(Label::from(main_label))
            );
        }
    }

    #[test]
    fn of_two_main_labels_in_the_priority_the_first_listed_is_chosen() {
        assert_eq!(
            main_label_chosen_among(&["cat::spec", "cat::dev"]),
            Ok(Label::from("cat::dev"))
        );
    }

    #[test]
    fn two_main_labels_of_which_one_is_not_in_the_priority_have_no_order() {
        assert_eq!(
            main_label_chosen_among(&["kind::bug", "cat::dev"]),
            Err(NoLineReason::MainLabelsWithoutPriority {
                main_labels: vec![Label::from("cat::dev"), Label::from("kind::bug")]
            })
        );
    }

    #[test]
    fn a_third_main_label_that_is_not_in_the_priority_leaves_all_three_without_order() {
        assert_eq!(
            main_label_chosen_among(&["cat::spec", "cat::dev", "kind::bug"]),
            Err(NoLineReason::MainLabelsWithoutPriority {
                main_labels: vec![
                    Label::from("cat::spec"),
                    Label::from("cat::dev"),
                    Label::from("kind::bug")
                ]
            })
        );
    }

    #[test]
    fn a_work_item_without_a_main_label_has_none_to_choose() {
        assert_eq!(
            main_label_chosen_among(&["unrelated"]),
            Err(NoLineReason::NoMainLabel)
        );
    }

    #[test]
    fn the_main_label_shared_by_two_lines_counts_once() {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        assert_eq!(
            chosen_main_label(
                &floor_configuration,
                &any_work_item().labelled(&["cat::support"])
            ),
            Ok(&Label::from("cat::support"))
        );
    }
}
