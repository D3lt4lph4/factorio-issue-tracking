//! How many work items left each line through each of its exits.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::item_position::is_open;
use crate::released::closed_since;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExitCount {
    pub label: String,
    pub count: u32,
}

/// An item carrying an exit label counts while open, and once closed only if closed since `since` (the released window).
pub fn counts_in_exit(item: &WorkItem, since: Option<DateTime<Utc>>) -> bool {
    is_open(item) || closed_since(item, since)
}

/// One list per line, one entry per exit in file order; `exits` are (line index, exit index) pairs, one per item.
pub fn exit_counts(
    factory: &Factory,
    exits: impl IntoIterator<Item = (usize, usize)>,
) -> Vec<Vec<ExitCount>> {
    let mut counts: Vec<Vec<ExitCount>> = factory
        .lines
        .iter()
        .map(|line| {
            line.exits
                .iter()
                .map(|exit| ExitCount {
                    label: exit.label.clone(),
                    count: 0,
                })
                .collect()
        })
        .collect();
    for (line, exit) in exits {
        counts[line][exit].count += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{at, ends, factory, line, step, with_exit, work_item};

    #[test]
    fn counts_per_exit() {
        let f = factory(vec![
            with_exit(
                with_exit(line("a", vec![step("a::x", 1, 1.0)], ends()), "a::no"),
                "a::dup",
            ),
            line("b", vec![step("b::x", 1, 1.0)], ends()),
        ]);
        let counts = exit_counts(&f, [(0, 1), (0, 1), (0, 0)]);
        assert_eq!(
            counts,
            vec![
                vec![
                    ExitCount {
                        label: "a::no".to_string(),
                        count: 1
                    },
                    ExitCount {
                        label: "a::dup".to_string(),
                        count: 2
                    }
                ],
                vec![]
            ]
        );
    }

    #[test]
    fn closed_items_count_within_the_window_only() {
        let mut item = work_item(1, &[]);
        assert!(counts_in_exit(&item, Some(at(20, 0))));
        item.state = "closed".to_string();
        item.closed_at = Some(at(10, 0));
        assert!(counts_in_exit(&item, None));
        assert!(counts_in_exit(&item, Some(at(9, 0))));
        assert!(!counts_in_exit(&item, Some(at(11, 0))));
    }
}
