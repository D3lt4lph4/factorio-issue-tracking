//! On which line a closed work item ended (the line of its last step), and whether that counts as released: the line `ends_at`.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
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
    factory: &Factory,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<usize> {
    let left_by_exit = factory
        .lines
        .iter()
        .flat_map(|line| &line.exits)
        .any(|exit| work_item.labels.contains(&exit.label));
    if is_open(work_item) || left_by_exit {
        return None;
    }
    last_step(factory, work_item, label_changes).map(|step_address| step_address.line_index)
}

/// The index of the line whose end released the item: the line it was closed on, when that line `ends_at`.
/// With `released_since`, only an item closed at or after that instant.
pub fn released_from_line(
    factory: &Factory,
    work_item_with_history: &WorkItemWithHistory,
    released_since: Option<DateTime<Utc>>,
) -> Option<usize> {
    let work_item = work_item_with_history.work_item;
    let line_index = closed_on_line(factory, work_item, &work_item_with_history.label_changes)?;
    let line_ends = matches!(
        factory.lines[line_index].destination,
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
    use crate::test_fixtures::{
        added, by_email, december, ends, factory, feeds, line, step, support_belts, with_exit,
        without_history, work_item,
    };

    fn two_lines() -> Factory {
        factory(vec![
            line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
            with_exit(
                line("dev", vec![step("dev::release", 1, 1.0)], ends()),
                "dev::wont-do",
            ),
        ])
    }

    fn is_released_at(
        factory: &Factory,
        work_item: &WorkItem,
        label_changes: &[&LabelChange],
        released_since: Option<DateTime<Utc>>,
    ) -> bool {
        let work_item_with_history = WorkItemWithHistory {
            label_changes: label_changes.to_vec(),
            ..without_history(work_item)
        };
        released_from_line(factory, &work_item_with_history, released_since).is_some()
    }

    fn closed(labels: &[&str]) -> WorkItem {
        let mut work_item = work_item(1, labels);
        work_item.state = "closed".to_string();
        work_item.closed_at = Some(december(10));
        work_item
    }

    #[test]
    fn closed_at_the_end_of_an_ending_line_is_released_at() {
        assert!(is_released_at(
            &two_lines(),
            &closed(&["dev::release"]),
            &[],
            None
        ));
    }

    #[test]
    fn open_item_is_not_released() {
        assert!(!is_released_at(
            &two_lines(),
            &work_item(1, &["dev::release"]),
            &[],
            None
        ));
    }

    #[test]
    fn closed_on_a_feeding_line_is_not_released() {
        assert!(!is_released_at(
            &two_lines(),
            &closed(&["spec::draft"]),
            &[],
            None
        ));
    }

    #[test]
    fn closed_through_an_exit_is_not_released() {
        assert!(!is_released_at(
            &two_lines(),
            &closed(&["dev::release", "dev::wont-do"]),
            &[],
            None
        ));
    }

    #[test]
    fn labels_removed_on_close_are_found_in_history() {
        let into_spec = added(1, "spec::draft", december(7));
        let into_release = added(1, "dev::release", december(9));
        assert!(is_released_at(
            &two_lines(),
            &closed(&[]),
            &[&into_spec, &into_release],
            None
        ));
        assert!(!is_released_at(&two_lines(), &closed(&[]), &[], None));
    }

    #[test]
    fn released_since_counts_only_recent_ones() {
        let work_item = closed(&["dev::release"]);
        assert!(is_released_at(
            &two_lines(),
            &work_item,
            &[],
            Some(december(10))
        ));
        assert!(!is_released_at(
            &two_lines(),
            &work_item,
            &[],
            Some(december(11))
        ));
    }

    #[test]
    fn a_closed_item_ended_on_the_line_of_its_last_step_feeding_or_not() {
        let lines = two_lines();
        assert_eq!(
            closed_on_line(&lines, &closed(&["spec::draft"]), &[]),
            Some(0)
        );
        assert_eq!(
            closed_on_line(&lines, &closed(&["dev::release"]), &[]),
            Some(1)
        );
        let into_spec = added(1, "spec::draft", december(7));
        let into_release = added(1, "dev::release", december(9));
        assert_eq!(
            closed_on_line(&lines, &closed(&[]), &[&into_spec, &into_release]),
            Some(1)
        );
    }

    #[test]
    fn an_open_item_one_never_at_a_step_and_one_in_an_exit_ended_on_no_line() {
        let lines = two_lines();
        assert_eq!(
            closed_on_line(&lines, &work_item(1, &["spec::draft"]), &[]),
            None
        );
        assert_eq!(closed_on_line(&lines, &closed(&["unrelated"]), &[]), None);
        assert_eq!(
            closed_on_line(&lines, &closed(&["dev::release", "dev::wont-do"]), &[]),
            None
        );
    }

    #[test]
    fn each_ending_line_releases_its_own_items() {
        let factory = factory(vec![
            line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
            line("dev", vec![step("dev::release", 1, 1.0)], ends()),
            line("ops", vec![step("ops::done", 1, 1.0)], ends()),
        ]);
        assert_eq!(
            released_from_line(&factory, &without_history(&closed(&["dev::release"])), None),
            Some(1)
        );
        assert_eq!(
            released_from_line(&factory, &without_history(&closed(&["ops::done"])), None),
            Some(2)
        );
        assert_eq!(
            released_from_line(&factory, &without_history(&closed(&["spec::draft"])), None),
            None
        );
    }

    #[test]
    fn among_lines_sharing_a_step_a_closed_item_ended_on_the_first_that_takes_it() {
        let haropa = closed(&["cat::support", "support::doing", "Haropa"]);
        assert_eq!(closed_on_line(&support_belts(), &haropa, &[]), Some(1));
        assert_eq!(
            released_from_line(&support_belts(), &without_history(&haropa), None),
            Some(1)
        );
        assert_eq!(
            closed_on_line(&support_belts(), &by_email(haropa), &[]),
            Some(0)
        );
        let other = closed(&["cat::support", "support::doing"]);
        assert_eq!(closed_on_line(&support_belts(), &other, &[]), Some(2));
    }
}
