//! On which line a closed work item ended (the line that held it last), and whether that counts as released: the line `ends_at`.

use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::floor_plan::line_destination::LineDestination;
use chrono::{DateTime, Utc};

use crate::computed::line_of_work_item::line_holding_work_item::HoldingLine;
use crate::computed::line_of_work_item::work_item_state::is_open;
use crate::computed::place_of_work_item::line_that_held_closed_work_item::line_that_held_closed_work_item;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;

/// Whether the item was closed at or after `released_since`; always true without it.
pub fn closed_since(work_item: &WorkItem, released_since: Option<DateTime<Utc>>) -> bool {
    match released_since {
        None => true,
        Some(released_since) => work_item
            .closed_at
            .is_some_and(|closed_at: DateTime<Utc>| closed_at >= released_since),
    }
}

/// The index of the line a closed item was on last. `None` for an open item, one that never was at a step of that line,
/// and one that left the line through an exit.
pub fn closed_on_line(
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<usize> {
    if is_open(work_item) {
        return None;
    }
    line_that_held_closed_work_item(floor_configuration, work_item, label_changes)
        .map(|holding_line: HoldingLine| holding_line.line_index)
}

/// The index of the line whose end released the item: the line it was closed on, when that line `ends_at`.
/// With `released_since`, only an item closed at or after that instant.
pub fn released_from_line(
    floor_configuration: &FloorConfiguration,
    work_item_with_history: &WorkItemWithHistory,
    released_since: Option<DateTime<Utc>>,
) -> Option<usize> {
    let work_item: &WorkItem = work_item_with_history.work_item;
    let line_index: usize = closed_on_line(
        floor_configuration,
        work_item,
        &work_item_with_history.label_changes,
    )?;
    let line_ends: bool = matches!(
        floor_configuration.lines[line_index].destination,
        LineDestination::EndsAt { .. }
    );
    if line_ends && closed_since(work_item, released_since) {
        Some(line_index)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// spec feeds dev, which ends and has an exit; ops ends too.
    fn floor_configuration_with_a_feeding_line() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec").with_step(step("spec::draft")).feeding("dev"),
            line("dev")
                .with_step(step("dev::release"))
                .with_exit("dev::wont-do"),
            line("ops").with_step(step("ops::done")),
        ])
    }

    fn work_item_closed_on_december_10(labels: &[&str]) -> WorkItem {
        any_work_item().labelled(labels).closed_on(december(10))
    }

    /// The work item goes to `spec::draft` on the line `spec`, then to `dev::release` on the line `dev`.
    fn moved_from_draft_to_release(work_item: &WorkItem) -> [LabelChange; 4] {
        [
            added(work_item.id, "cat::spec", december(7)),
            added(work_item.id, "spec::draft", december(7)),
            added(work_item.id, "cat::dev", december(9)),
            added(work_item.id, "dev::release", december(9)),
        ]
    }

    /// The key of the line whose end released a work item without history, whenever it was closed.
    fn line_key_releasing(work_item: &WorkItem) -> Option<String> {
        let floor_configuration: FloorConfiguration = floor_configuration_with_a_feeding_line();
        let line_index: Option<usize> =
            released_from_line(&floor_configuration, &without_history(work_item), None);
        line_key_at(&floor_configuration, line_index).map(str::to_string)
    }

    #[test]
    fn a_work_item_closed_at_the_end_of_an_ending_line_is_released_from_it() {
        assert_eq!(
            line_key_releasing(&work_item_closed_on_december_10(&[
                "cat::dev",
                "dev::release"
            ])),
            Some("dev".to_string())
        );
    }

    #[test]
    fn each_ending_line_releases_its_own_work_items() {
        assert_eq!(
            line_key_releasing(&work_item_closed_on_december_10(&["cat::ops", "ops::done"])),
            Some("ops".to_string())
        );
    }

    #[test]
    fn an_open_work_item_is_not_released() {
        let open_work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::release"]);
        assert_eq!(line_key_releasing(&open_work_item), None);
    }

    #[test]
    fn a_work_item_closed_on_a_feeding_line_is_not_released() {
        assert_eq!(
            line_key_releasing(&work_item_closed_on_december_10(&[
                "cat::spec",
                "spec::draft"
            ])),
            None
        );
    }

    #[test]
    fn a_work_item_closed_through_an_exit_is_not_released() {
        assert_eq!(
            line_key_releasing(&work_item_closed_on_december_10(&[
                "cat::dev",
                "dev::release",
                "dev::wont-do"
            ])),
            None
        );
    }

    #[test]
    fn a_closed_work_item_without_labels_nor_history_is_not_released() {
        assert_eq!(
            line_key_releasing(&work_item_closed_on_december_10(&[])),
            None
        );
    }

    #[test]
    fn a_work_item_whose_labels_were_removed_on_closing_is_released_by_its_history() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_a_feeding_line();
        let closed_work_item: WorkItem = work_item_closed_on_december_10(&[]);
        let label_changes: [LabelChange; 4] = moved_from_draft_to_release(&closed_work_item);
        let work_item_with_history: WorkItemWithHistory<'_> = WorkItemWithHistory {
            label_changes: label_changes.iter().collect(),
            ..without_history(&closed_work_item)
        };
        let line_index: Option<usize> =
            released_from_line(&floor_configuration, &work_item_with_history, None);
        assert_eq!(line_key_at(&floor_configuration, line_index), Some("dev"));
    }

    /// Whether a work item closed at the end of `dev` on 10 December is released in the period starting then.
    fn is_released_in_period_from(period_start: DateTime<Utc>) -> bool {
        released_from_line(
            &floor_configuration_with_a_feeding_line(),
            &without_history(&work_item_closed_on_december_10(&[
                "cat::dev",
                "dev::release",
            ])),
            Some(period_start),
        )
        .is_some()
    }

    #[test]
    fn a_work_item_closed_before_the_period_is_not_released_in_it() {
        assert!(!is_released_in_period_from(december(11)));
    }

    #[test]
    fn a_work_item_closed_at_the_very_start_of_the_period_is_released_in_it() {
        assert!(is_released_in_period_from(december(10)));
    }

    /// The key of the line that a work item without history ended on.
    fn line_key_ending(
        floor_configuration: &FloorConfiguration,
        work_item: &WorkItem,
    ) -> Option<String> {
        let line_index: Option<usize> = closed_on_line(floor_configuration, work_item, &[]);
        line_key_at(floor_configuration, line_index).map(str::to_string)
    }

    #[test]
    fn a_work_item_closed_on_a_feeding_line_ended_on_it() {
        assert_eq!(
            line_key_ending(
                &floor_configuration_with_a_feeding_line(),
                &work_item_closed_on_december_10(&["cat::spec", "spec::draft"])
            ),
            Some("spec".to_string())
        );
    }

    #[test]
    fn a_work_item_closed_on_an_ending_line_ended_on_it() {
        assert_eq!(
            line_key_ending(
                &floor_configuration_with_a_feeding_line(),
                &work_item_closed_on_december_10(&["cat::dev", "dev::release"])
            ),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_closed_work_item_without_labels_ended_on_the_last_line_of_its_history() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_a_feeding_line();
        let closed_work_item: WorkItem = work_item_closed_on_december_10(&[]);
        let label_changes: [LabelChange; 4] = moved_from_draft_to_release(&closed_work_item);
        let line_index: Option<usize> = closed_on_line(
            &floor_configuration,
            &closed_work_item,
            &label_changes.iter().collect::<Vec<&LabelChange>>(),
        );
        assert_eq!(line_key_at(&floor_configuration, line_index), Some("dev"));
    }

    #[test]
    fn an_open_work_item_ended_on_no_line() {
        let open_work_item: WorkItem = any_work_item().labelled(&["cat::spec", "spec::draft"]);
        assert_eq!(
            line_key_ending(&floor_configuration_with_a_feeding_line(), &open_work_item),
            None
        );
    }

    #[test]
    fn a_closed_work_item_that_was_never_at_a_step_ended_on_no_line() {
        let never_started_work_item: WorkItem = work_item_closed_on_december_10(&["unrelated"]);
        assert_eq!(
            line_key_ending(
                &floor_configuration_with_a_feeding_line(),
                &never_started_work_item
            ),
            None
        );
    }

    #[test]
    fn a_work_item_closed_through_an_exit_ended_on_no_line() {
        let work_item_that_left_by_exit: WorkItem =
            work_item_closed_on_december_10(&["cat::dev", "dev::release", "dev::wont-do"]);
        assert_eq!(
            line_key_ending(
                &floor_configuration_with_a_feeding_line(),
                &work_item_that_left_by_exit
            ),
            None
        );
    }

    #[test]
    fn a_closed_work_item_with_the_exit_label_of_another_line_ended_on_its_own_line() {
        let work_item_of_ops: WorkItem =
            work_item_closed_on_december_10(&["cat::ops", "ops::done", "dev::wont-do"]);
        assert_eq!(
            line_key_ending(
                &floor_configuration_with_a_feeding_line(),
                &work_item_of_ops
            ),
            Some("ops".to_string())
        );
    }

    // The three support belts share the step `support::doing`.

    /// Closed at the step that the support belts share.
    fn closed_support_request_of_haropa() -> WorkItem {
        work_item_closed_on_december_10(&["cat::support", "support::doing", "Haropa"])
    }

    #[test]
    fn a_closed_work_item_of_a_client_ended_on_the_belt_of_that_client() {
        assert_eq!(
            line_key_ending(
                &support_belts_floor_configuration(),
                &closed_support_request_of_haropa()
            ),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_closed_work_item_of_a_client_created_by_email_ended_on_the_email_belt() {
        assert_eq!(
            line_key_ending(
                &support_belts_floor_configuration(),
                &closed_support_request_of_haropa().created_by_email()
            ),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_closed_work_item_of_no_listed_client_ended_on_the_shared_belt() {
        let work_item_of_nobody: WorkItem =
            work_item_closed_on_december_10(&["cat::support", "support::doing"]);
        assert_eq!(
            line_key_ending(&support_belts_floor_configuration(), &work_item_of_nobody),
            Some("support".to_string())
        );
    }

    #[test]
    fn a_closed_work_item_of_a_client_is_released_from_the_belt_of_that_client() {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        let line_index: Option<usize> = released_from_line(
            &floor_configuration,
            &without_history(&closed_support_request_of_haropa()),
            None,
        );
        assert_eq!(
            line_key_at(&floor_configuration, line_index),
            Some("haropa")
        );
    }
}
