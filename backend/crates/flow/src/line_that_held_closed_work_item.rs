//! The line a closed work item was on last. Its labels may have been removed when it was closed, so its history counts.

use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::exit_plan::Exit;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::step_plan::Step;
use factory_domain::label::Label;

use crate::line_holding_work_item::{
    HoldingLine, line_holding_work_item, line_of_main_label_taking,
};
use crate::no_line_reason::NoLineReason;

/// The line whose main label the item carries or, when it carries none any more, received last. `None` when it never
/// was at a step of that line, or left it through an exit.
pub fn line_that_held_closed_work_item<'a>(
    floor_configuration: &'a FloorConfiguration,
    closed_work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<HoldingLine<'a>> {
    let holding_line: HoldingLine =
        match line_holding_work_item(floor_configuration, closed_work_item) {
            Err(NoLineReason::NoMainLabel) => {
                let main_label: &Label =
                    main_label_received_last(floor_configuration, label_changes)?;
                line_of_main_label_taking(floor_configuration, main_label, closed_work_item)
            }
            holding_line => holding_line,
        }
        .ok()?;
    let left_through_exit: bool = holding_line
        .line
        .exits
        .iter()
        .any(|exit: &Exit| closed_work_item.labels.contains(&exit.label));
    (!left_through_exit && was_at_a_step(holding_line.line, closed_work_item, label_changes))
        .then_some(holding_line)
}

fn main_label_received_last<'a>(
    floor_configuration: &FloorConfiguration,
    label_changes: &[&'a LabelChange],
) -> Option<&'a Label> {
    label_changes
        .iter()
        .filter(|label_change: &&&LabelChange| {
            label_change.action == LabelAction::Added
                && floor_configuration
                    .lines
                    .iter()
                    .any(|line: &Line| line.main_label == label_change.label)
        })
        .max_by_key(|label_change: &&&LabelChange| -> DateTime<Utc> { label_change.changed_at })
        .map(|label_change: &&'a LabelChange| &label_change.label)
}

/// Judged from the labels the item carries and from every label ever added to it.
fn was_at_a_step(line: &Line, work_item: &WorkItem, label_changes: &[&LabelChange]) -> bool {
    line.steps.iter().any(|step: &Step| {
        work_item.labels.contains(&step.label)
            || label_changes.iter().any(|label_change: &&LabelChange| {
                label_change.action == LabelAction::Added && label_change.label == step.label
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// The key of the line that held a work item closed with these labels, after each of `added_labels` was added in
    /// turn, one a day.
    fn line_key_after(labels: &[&str], added_labels: &[&str]) -> Option<String> {
        let closed_work_item: WorkItem = any_work_item().labelled(labels).closed_on(december(11));
        let label_changes: Vec<LabelChange> = (7..)
            .zip(added_labels)
            .map(|(day, label): (u32, &&str)| added(closed_work_item.id, label, december(day)))
            .collect();
        line_that_held_closed_work_item(
            &bugs_dev_and_support_floor_configuration(),
            &closed_work_item,
            &label_changes.iter().collect::<Vec<&LabelChange>>(),
        )
        .map(|holding_line: HoldingLine| holding_line.line.key.clone())
    }

    #[test]
    fn a_closed_work_item_that_kept_its_main_label_was_on_the_line_of_it() {
        assert_eq!(
            line_key_after(&["cat::support"], &["support::doing"]),
            Some("support".to_string())
        );
    }

    // dev and support share the step label `dev::go-prod`.

    #[test]
    fn at_a_step_shared_by_two_lines_the_main_label_says_which_line_it_was_on() {
        assert_eq!(
            line_key_after(&["cat::support"], &["dev::go-prod"]),
            Some("support".to_string())
        );
        assert_eq!(
            line_key_after(&["cat::dev"], &["dev::go-prod"]),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_closed_work_item_without_labels_was_on_the_line_of_the_main_label_it_received_last() {
        assert_eq!(
            line_key_after(
                &[],
                &["kind::bug", "bug::analyze", "cat::dev", "dev::doing"]
            ),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_closed_work_item_that_never_carried_a_main_label_was_on_no_line() {
        assert_eq!(line_key_after(&[], &["dev::doing"]), None);
    }

    #[test]
    fn a_closed_work_item_without_labels_nor_history_was_on_no_line() {
        assert_eq!(line_key_after(&[], &[]), None);
    }

    #[test]
    fn a_closed_work_item_that_never_was_at_a_step_of_its_line_was_not_on_it() {
        assert_eq!(line_key_after(&["cat::dev", "dev::backlog"], &[]), None);
    }
}
