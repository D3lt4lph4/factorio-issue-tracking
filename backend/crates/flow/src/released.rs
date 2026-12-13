//! Whether a closed work item counts as released: its last step belonged to a line that `ends_at`.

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

/// A closed item carrying an exit label left its line another way and is not released.
pub fn is_released(
    factory: &Factory,
    item: &WorkItem,
    history: &[&LabelChange],
    since: Option<DateTime<Utc>>,
) -> bool {
    let in_exit = factory
        .lines
        .iter()
        .flat_map(|line| &line.exits)
        .any(|exit| item.labels.contains(&exit.label));
    !is_open(item)
        && closed_since(item, since)
        && !in_exit
        && last_step(factory, item, history).is_some_and(|at| {
            matches!(
                at.line_in(factory).destination,
                LineDestination::EndsAt { .. }
            )
        })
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

    fn closed(labels: &[&str]) -> WorkItem {
        let mut item = work_item(1, labels);
        item.state = "closed".to_string();
        item.closed_at = Some(at(10, 0));
        item
    }

    #[test]
    fn closed_at_the_end_of_an_ending_line_is_released() {
        assert!(is_released(
            &two_lines(),
            &closed(&["dev::release"]),
            &[],
            None
        ));
    }

    #[test]
    fn open_item_is_not_released() {
        assert!(!is_released(
            &two_lines(),
            &work_item(1, &["dev::release"]),
            &[],
            None
        ));
    }

    #[test]
    fn closed_on_a_feeding_line_is_not_released() {
        assert!(!is_released(
            &two_lines(),
            &closed(&["spec::draft"]),
            &[],
            None
        ));
    }

    #[test]
    fn closed_through_an_exit_is_not_released() {
        assert!(!is_released(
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
        assert!(is_released(
            &two_lines(),
            &closed(&[]),
            &[&into_spec, &into_release],
            None
        ));
        assert!(!is_released(&two_lines(), &closed(&[]), &[], None));
    }

    #[test]
    fn released_since_counts_only_recent_ones() {
        let item = closed(&["dev::release"]);
        assert!(is_released(&two_lines(), &item, &[], Some(at(10, 0))));
        assert!(!is_released(&two_lines(), &item, &[], Some(at(11, 0))));
    }
}
