//! How many work items left each line through each of its exits.

use chrono::{DateTime, Utc};
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::item_position::ItemPosition;
use crate::positioned_factory::PositionedFactory;
use crate::released::closed_since;
use crate::work_item_state::is_open;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExitCount {
    pub label: String,
    pub work_item_count: u32,
}

/// An item carrying an exit label counts while open, and once closed only if closed since `released_since`.
fn counts_in_exit(work_item: &WorkItem, released_since: Option<DateTime<Utc>>) -> bool {
    is_open(work_item) || closed_since(work_item, released_since)
}

/// One per exit of the line, in the order of the configuration.
pub fn exit_counts(positioned_factory: &PositionedFactory, line_index: usize) -> Vec<ExitCount> {
    positioned_factory.factory.lines[line_index]
        .exits
        .iter()
        .enumerate()
        .map(|(exit_index, exit)| {
            let in_this_exit = ItemPosition::InExit {
                line_index,
                exit_index,
            };
            ExitCount {
                label: exit.label.clone(),
                work_item_count: positioned_factory
                    .positioned_work_items
                    .iter()
                    .filter(|positioned_work_item| {
                        positioned_work_item.item_position == in_this_exit
                    })
                    .filter(|positioned_work_item| {
                        counts_in_exit(
                            positioned_work_item.work_item_with_history.work_item,
                            positioned_factory.snapshot_period.released_since,
                        )
                    })
                    .count() as u32,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        december, ends, everything_until, factory, line, positioned_factory, step,
        synced_work_items, with_exit, work_item,
    };

    #[test]
    fn counts_per_exit() {
        let factory = factory(vec![
            with_exit(
                with_exit(line("a", vec![step("a::x", 1, 1.0)], ends()), "a::no"),
                "a::dup",
            ),
            line("b", vec![step("b::x", 1, 1.0)], ends()),
        ]);
        let work_items = [
            work_item(1, &["a::dup"]),
            work_item(2, &["a::dup"]),
            work_item(3, &["a::no"]),
        ];
        let synced_factory = synced_work_items(&work_items);
        let period = everything_until(december(11));
        let positioned_factory = positioned_factory(&factory, &synced_factory, &period);
        assert_eq!(
            exit_counts(&positioned_factory, 0),
            vec![
                ExitCount {
                    label: "a::no".to_string(),
                    work_item_count: 1
                },
                ExitCount {
                    label: "a::dup".to_string(),
                    work_item_count: 2
                }
            ]
        );
        assert_eq!(exit_counts(&positioned_factory, 1), vec![]);
    }

    #[test]
    fn closed_items_count_within_the_window_only() {
        let mut work_item = work_item(1, &[]);
        assert!(counts_in_exit(&work_item, Some(december(20))));
        work_item.state = "closed".to_string();
        work_item.closed_at = Some(december(10));
        assert!(counts_in_exit(&work_item, None));
        assert!(counts_in_exit(&work_item, Some(december(9))));
        assert!(!counts_in_exit(&work_item, Some(december(11))));
    }
}
