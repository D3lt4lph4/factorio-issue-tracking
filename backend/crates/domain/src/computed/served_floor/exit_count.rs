//! How many work items left each line through each of its exits.

use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::exit_plan::Exit;
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::label::Label;
use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

use crate::computed::line_of_work_item::work_item_state::is_open;
use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::released::closed_since;
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;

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
        .map(|(exit_index, exit): (usize, &Exit)| {
            let work_item_position_in_exit: WorkItemPosition = WorkItemPosition::InExit {
                line_index,
                exit_index,
            };
            ExitCount {
                label: exit.label.clone(),
                work_item_count: positioned_floor
                    .positioned_work_items
                    .iter()
                    .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
                        positioned_work_item.work_item_position == work_item_position_in_exit
                    })
                    .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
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
    use crate::computed::floor_plan::FloorConfiguration;
    use crate::computed::served_floor::snapshot_period::SnapshotPeriod;
    use crate::computed::synced_floor::SyncedFloor;
    use crate::test_fixtures::*;

    /// The exits of the line of that key on 11 December, with these work items synced.
    fn exit_counts_of_line(
        line_key: &str,
        floor_configuration: &FloorConfiguration,
        work_items: &[WorkItem],
    ) -> Vec<ExitCount> {
        let synced_floor: SyncedFloor = synced_floor_of(work_items);
        let snapshot_period: SnapshotPeriod = everything_until(december(11));
        exit_counts(
            &positioned_floor(floor_configuration, &synced_floor, &snapshot_period),
            line_in(floor_configuration, line_key).line_index,
        )
    }

    /// The line `spec` has two exits, `dev` has none.
    fn floor_configuration_with_two_exits() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_exit("spec::no-dev")
                .with_exit("spec::duplicate"),
            line("dev"),
        ])
    }

    #[test]
    fn each_exit_of_a_line_counts_its_own_work_items() {
        let work_items: [WorkItem; 3] = [
            any_work_item().labelled(&["cat::spec", "spec::duplicate"]),
            any_work_item().labelled(&["cat::spec", "spec::duplicate"]),
            any_work_item().labelled(&["cat::spec", "spec::no-dev"]),
        ];
        assert_eq!(
            exit_counts_of_line("spec", &floor_configuration_with_two_exits(), &work_items),
            vec![
                ExitCount {
                    label: Label::from("spec::no-dev"),
                    work_item_count: 1
                },
                ExitCount {
                    label: Label::from("spec::duplicate"),
                    work_item_count: 2
                }
            ]
        );
    }

    #[test]
    fn a_line_without_exits_has_no_exit_count() {
        let work_item_in_exit_of_spec: WorkItem =
            any_work_item().labelled(&["cat::spec", "spec::duplicate"]);
        assert_eq!(
            exit_counts_of_line(
                "dev",
                &floor_configuration_with_two_exits(),
                &[work_item_in_exit_of_spec]
            ),
            vec![]
        );
    }

    #[test]
    fn a_work_item_closed_through_an_exit_of_a_line_shipping_by_train_counts_in_that_exit() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("support")
                .with_step(step("support::doing"))
                .with_exit("support::refused")
                .shipping_by_train(),
        ]);
        let refused_work_item: WorkItem = any_work_item()
            .labelled(&["cat::support", "support::doing", "support::refused"])
            .closed_on(december(10));
        assert_eq!(
            exit_counts_of_line("support", &floor_configuration, &[refused_work_item]),
            vec![ExitCount {
                label: Label::from("support::refused"),
                work_item_count: 1
            }]
        );
    }

    #[test]
    fn an_open_work_item_counts_in_its_exit_whatever_the_period() {
        let period_start_after_its_creation: DateTime<Utc> = december(20);
        assert!(counts_in_exit(
            &any_work_item(),
            Some(period_start_after_its_creation)
        ));
    }

    #[test]
    fn a_closed_work_item_counts_in_its_exit_only_when_closed_within_the_period() {
        let closed_work_item: WorkItem = any_work_item().closed_on(december(10));
        let period_start_before_closing: DateTime<Utc> = december(9);
        let period_start_after_closing: DateTime<Utc> = december(11);
        assert!(counts_in_exit(
            &closed_work_item,
            Some(period_start_before_closing)
        ));
        assert!(!counts_in_exit(
            &closed_work_item,
            Some(period_start_after_closing)
        ));
    }

    #[test]
    fn every_closed_work_item_counts_in_its_exit_when_the_period_has_no_start() {
        let closed_work_item: WorkItem = any_work_item().closed_on(december(10));
        assert!(counts_in_exit(&closed_work_item, None));
    }
}
