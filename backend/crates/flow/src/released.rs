//! On which line a closed work item ended (the line of its last step), and whether that counts as released: the line `ends_at`.

use chrono::{DateTime, Utc};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label_change::LabelChange;
use factory_domain::line::LineDestination;
use factory_domain::work_item::WorkItem;

use crate::last_step::last_step;
use crate::work_item_state::is_open;
use crate::work_item_with_history::WorkItemWithHistory;

/// Whether the item was closed at or after `released_since`; always true without it.
pub fn closed_since(work_item: &WorkItem, released_since: Option<DateTime<Utc>>) -> bool {
    match released_since {
        None => true,
        Some(released_since) => work_item
            .closed_at
            .is_some_and(|closed_at| closed_at >= released_since),
    }
}

/// The index of the line a closed item was on last: the line of the step it entered most recently.
/// `None` for an open item, one that never was at a step, and one carrying an exit label (it left its line another way).
pub fn closed_on_line(
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<usize> {
    let left_by_exit: bool = floor_configuration
        .lines
        .iter()
        .flat_map(|line| &line.exits)
        .any(|exit| work_item.labels.contains(&exit.label));
    if is_open(work_item) || left_by_exit {
        return None;
    }
    last_step(floor_configuration, work_item, label_changes)
        .map(|step_address| step_address.line_index)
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

    /// spec feeds dev, which ends and has an exit.
    fn floor_configuration_with_a_feeding_line() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec").with_step(step("spec::draft")).feeding("dev"),
            line("dev")
                .with_step(step("dev::release"))
                .with_exit("dev::wont-do"),
        ])
    }

    /// Closed on 10 December.
    fn closed_work_item(labels: &[&str]) -> WorkItem {
        work_item(1).labelled(labels).closed_on(december(10))
    }

    /// Whether a work item without history is released, whenever it was closed.
    fn is_ever_released(work_item: &WorkItem) -> bool {
        is_released(&without_history(work_item), None)
    }

    fn is_released(
        work_item_with_history: &WorkItemWithHistory,
        released_since: Option<DateTime<Utc>>,
    ) -> bool {
        released_from_line(
            &floor_configuration_with_a_feeding_line(),
            work_item_with_history,
            released_since,
        )
        .is_some()
    }

    #[test]
    fn a_work_item_closed_at_the_end_of_an_ending_line_is_released() {
        assert!(is_ever_released(&closed_work_item(&["dev::release"])));
    }

    #[test]
    fn an_open_work_item_is_not_released() {
        assert!(!is_ever_released(&work_item(1).labelled(&["dev::release"])));
    }

    #[test]
    fn a_work_item_closed_on_a_feeding_line_is_not_released() {
        assert!(!is_ever_released(&closed_work_item(&["spec::draft"])));
    }

    #[test]
    fn a_work_item_closed_through_an_exit_is_not_released() {
        assert!(!is_ever_released(&closed_work_item(&[
            "dev::release",
            "dev::wont-do"
        ])));
    }

    #[test]
    fn a_work_item_whose_labels_were_removed_on_closing_is_released_by_its_history() {
        let closed_work_item: WorkItem = closed_work_item(&[]);
        let into_spec: LabelChange = added(1, "spec::draft", december(7));
        let into_release: LabelChange = added(1, "dev::release", december(9));
        let work_item_with_history: WorkItemWithHistory<'_> = WorkItemWithHistory {
            label_changes: vec![&into_spec, &into_release],
            ..without_history(&closed_work_item)
        };
        assert!(is_released(&work_item_with_history, None));
        assert!(!is_ever_released(&closed_work_item));
    }

    #[test]
    fn a_work_item_closed_before_the_period_is_not_released_in_it() {
        let closed_work_item: WorkItem = closed_work_item(&["dev::release"]);
        let work_item_with_history: WorkItemWithHistory<'_> = without_history(&closed_work_item);
        assert!(is_released(&work_item_with_history, Some(december(10))));
        assert!(!is_released(&work_item_with_history, Some(december(11))));
    }

    #[test]
    fn a_closed_work_item_ended_on_the_line_of_its_last_step_feeding_or_not() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_a_feeding_line();
        assert_eq!(
            closed_on_line(
                &floor_configuration,
                &closed_work_item(&["spec::draft"]),
                &[]
            ),
            Some(0)
        );
        assert_eq!(
            closed_on_line(
                &floor_configuration,
                &closed_work_item(&["dev::release"]),
                &[]
            ),
            Some(1)
        );
        let into_spec: LabelChange = added(1, "spec::draft", december(7));
        let into_release: LabelChange = added(1, "dev::release", december(9));
        assert_eq!(
            closed_on_line(
                &floor_configuration,
                &closed_work_item(&[]),
                &[&into_spec, &into_release]
            ),
            Some(1)
        );
    }

    #[test]
    fn an_open_work_item_ended_on_no_line() {
        let open_work_item: WorkItem = work_item(1).labelled(&["spec::draft"]);
        assert_eq!(
            closed_on_line(
                &floor_configuration_with_a_feeding_line(),
                &open_work_item,
                &[]
            ),
            None
        );
    }

    #[test]
    fn a_closed_work_item_that_was_never_at_a_step_ended_on_no_line() {
        let never_started: WorkItem = closed_work_item(&["unrelated"]);
        assert_eq!(
            closed_on_line(
                &floor_configuration_with_a_feeding_line(),
                &never_started,
                &[]
            ),
            None
        );
    }

    #[test]
    fn a_work_item_closed_through_an_exit_ended_on_no_line() {
        let left_by_exit: WorkItem = closed_work_item(&["dev::release", "dev::wont-do"]);
        assert_eq!(
            closed_on_line(
                &floor_configuration_with_a_feeding_line(),
                &left_by_exit,
                &[]
            ),
            None
        );
    }

    #[test]
    fn each_ending_line_releases_its_own_work_items() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("spec").with_step(step("spec::draft")).feeding("dev"),
            line("dev").with_step(step("dev::release")),
            line("ops").with_step(step("ops::done")),
        ]);
        let released_from = |step_label: &str| {
            let closed_work_item: WorkItem = closed_work_item(&[step_label]);
            released_from_line(
                &floor_configuration,
                &without_history(&closed_work_item),
                None,
            )
        };
        assert_eq!(released_from("dev::release"), Some(1));
        assert_eq!(released_from("ops::done"), Some(2));
        assert_eq!(released_from("spec::draft"), None);
    }

    #[test]
    fn among_lines_sharing_a_step_a_closed_work_item_ended_on_the_first_that_takes_it() {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        let of_haropa: WorkItem = closed_work_item(&["cat::support", "support::doing", "Haropa"]);
        assert_eq!(
            closed_on_line(&floor_configuration, &of_haropa, &[]),
            Some(1)
        );
        assert_eq!(
            closed_on_line(&floor_configuration, &of_haropa.created_by_email(), &[]),
            Some(0)
        );
        let of_nobody: WorkItem = closed_work_item(&["cat::support", "support::doing"]);
        assert_eq!(
            closed_on_line(&floor_configuration, &of_nobody, &[]),
            Some(2)
        );
    }

    #[test]
    fn among_lines_sharing_a_step_the_first_that_takes_a_closed_work_item_releases_it() {
        let of_haropa: WorkItem = closed_work_item(&["cat::support", "support::doing", "Haropa"]);
        assert_eq!(
            released_from_line(
                &support_belts_floor_configuration(),
                &without_history(&of_haropa),
                None
            ),
            Some(1)
        );
    }
}
