//! Whether a closed work item counts as released, and at the end of which line: its last step belonged to a line that `ends_at`.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::label_change::LabelChange;
use factory_domain::line::LineDestination;
use factory_domain::work_item::WorkItem;

use crate::item_position::{is_open, last_step};

/// Whether the item was closed at or after `since`; always true without `since`.
pub fn closed_since(item: &WorkItem, since: Option<DateTime<Utc>>) -> bool {
    match since {
        None => true,
        Some(since) => item.closed_at.is_some_and(|closed_at| closed_at >= since),
    }
}

/// The index of the line whose end released the item; `None` when it is not released.
/// A closed item carrying an exit label left its line another way and is not released.
pub fn released_from_line(
    factory: &Factory,
    item: &WorkItem,
    history: &[&LabelChange],
    since: Option<DateTime<Utc>>,
) -> Option<usize> {
    let in_exit = factory
        .lines
        .iter()
        .flat_map(|line| &line.exits)
        .any(|exit| item.labels.contains(&exit.label));
    if is_open(item) || !closed_since(item, since) || in_exit {
        return None;
    }
    last_step(factory, item, history)
        .filter(|at| {
            matches!(
                at.line_in(factory).destination,
                LineDestination::EndsAt { .. }
            )
        })
        .map(|at| at.line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{added, at, ends, factory, feeds, line, step, with_exit, work_item};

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
        item: &WorkItem,
        history: &[&LabelChange],
        since: Option<DateTime<Utc>>,
    ) -> bool {
        released_from_line(factory, item, history, since).is_some()
    }

    fn closed(labels: &[&str]) -> WorkItem {
        let mut item = work_item(1, labels);
        item.state = "closed".to_string();
        item.closed_at = Some(at(10, 0));
        item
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
        let into_spec = added(1, "spec::draft", at(7, 0));
        let into_release = added(1, "dev::release", at(9, 0));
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
        let item = closed(&["dev::release"]);
        assert!(is_released_at(&two_lines(), &item, &[], Some(at(10, 0))));
        assert!(!is_released_at(&two_lines(), &item, &[], Some(at(11, 0))));
    }

    #[test]
    fn each_ending_line_releases_its_own_items() {
        let factory = factory(vec![
            line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
            line("dev", vec![step("dev::release", 1, 1.0)], ends()),
            line("ops", vec![step("ops::done", 1, 1.0)], ends()),
        ]);
        assert_eq!(
            released_from_line(&factory, &closed(&["dev::release"]), &[], None),
            Some(1)
        );
        assert_eq!(
            released_from_line(&factory, &closed(&["ops::done"]), &[], None),
            Some(2)
        );
        assert_eq!(
            released_from_line(&factory, &closed(&["spec::draft"]), &[], None),
            None
        );
    }
}
