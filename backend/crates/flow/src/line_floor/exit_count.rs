//! How many work items left each line through each of its exits.

use chrono::{DateTime, Utc};
use factory_domain::label::Label;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::positioned_floor::PositionedFloor;
use crate::released::closed_since;
use crate::work_item_position::WorkItemPosition;
use crate::work_item_state::is_open;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExitCount {
    pub label: Label,
    pub work_item_count: u32,
}

/// An item carrying an exit label counts while open, and once closed only if closed since `released_since`.
fn counts_in_exit(work_item: &WorkItem, released_since: Option<DateTime<Utc>>) -> bool {
    is_open(work_item) || closed_since(work_item, released_since)
}

/// One per exit of the line, in the order of the configuration.
pub fn exit_counts(positioned_floor: &PositionedFloor, line_index: usize) -> Vec<ExitCount> {
    positioned_floor.floor_configuration.lines[line_index]
        .exits
        .iter()
        .enumerate()
        .map(|(exit_index, exit)| {
            let work_item_position_in_exit: WorkItemPosition = WorkItemPosition::InExit {
                line_index,
                exit_index,
            };
            ExitCount {
                label: exit.label.clone(),
                work_item_count: positioned_floor
                    .positioned_work_items
                    .iter()
                    .filter(|positioned_work_item| {
                        positioned_work_item.work_item_position == work_item_position_in_exit
                    })
                    .filter(|positioned_work_item| {
                        counts_in_exit(
                            positioned_work_item.work_item_with_history.work_item,
                            positioned_floor.snapshot_period.released_since,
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
    use crate::snapshot_period::SnapshotPeriod;
    use crate::test_fixtures::*;
    use factory_domain::floor_configuration::FloorConfiguration;
    use factory_domain::synced_floor::SyncedFloor;

    /// The line `a` has two exits, `b` has none.
    fn floor_configuration_with_two_exits() -> FloorConfiguration {
        floor_configuration(vec![
            line("a").with_exit("a::no").with_exit("a::dup"),
            line("b"),
        ])
    }

    #[test]
    fn each_exit_of_a_line_counts_its_own_work_items() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_two_exits();
        let synced_floor: SyncedFloor = synced_work_items(&[
            work_item(1).labelled(&["a::dup"]),
            work_item(2).labelled(&["a::dup"]),
            work_item(3).labelled(&["a::no"]),
        ]);
        let snapshot_period: SnapshotPeriod = everything_until(december(11));
        let positioned_floor: PositionedFloor<'_> =
            positioned_floor(&floor_configuration, &synced_floor, &snapshot_period);
        assert_eq!(
            exit_counts(&positioned_floor, 0),
            vec![
                ExitCount {
                    label: Label::from("a::no"),
                    work_item_count: 1
                },
                ExitCount {
                    label: Label::from("a::dup"),
                    work_item_count: 2
                }
            ]
        );
        assert_eq!(exit_counts(&positioned_floor, 1), vec![]);
    }

    #[test]
    fn a_work_item_closed_through_an_exit_of_a_line_shipping_by_train_counts_in_that_exit() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("support")
                .with_step(step("support::doing"))
                .with_exit("support::refused")
                .shipping_by_train(),
        ]);
        let synced_floor: SyncedFloor = synced_work_items(&[work_item(1)
            .labelled(&["support::doing", "support::refused"])
            .closed_on(december(10))]);
        let snapshot_period: SnapshotPeriod = everything_until(december(11));
        let positioned_floor: PositionedFloor<'_> =
            positioned_floor(&floor_configuration, &synced_floor, &snapshot_period);
        assert_eq!(
            exit_counts(&positioned_floor, 0),
            vec![ExitCount {
                label: Label::from("support::refused"),
                work_item_count: 1
            }]
        );
    }

    #[test]
    fn an_open_work_item_counts_in_its_exit_whatever_the_period() {
        assert!(counts_in_exit(&work_item(1), Some(december(20))));
    }

    #[test]
    fn a_closed_work_item_counts_in_its_exit_only_when_closed_within_the_period() {
        let closed_work_item: WorkItem = work_item(1).closed_on(december(10));
        assert!(counts_in_exit(&closed_work_item, None));
        assert!(counts_in_exit(&closed_work_item, Some(december(9))));
        assert!(!counts_in_exit(&closed_work_item, Some(december(11))));
    }
}
