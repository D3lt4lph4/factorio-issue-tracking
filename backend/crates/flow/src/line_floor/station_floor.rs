//! A station of a line: its state, the belt before it and its items.

use crate::line_floor::station_load::StationLoad;
use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::floor_work_item::{FloorWorkItem, floor_work_item};
use crate::line_floor::station_load::station_load;
use crate::line_floor::station_state::{BeltState, StationState, belt_state, station_state};
use crate::line_floor::storage_floor::stored_work_item_count;
use crate::line_floor::work_item_at_step::work_items_at_step;
use crate::line_floor::work_item_place::work_items_with_place;
use crate::line_floor::work_item_warnings::WorkItemWarning;
use crate::next_step::next_step;
use crate::positioned_floor::PositionedFloor;
use crate::step_address::StepAddress;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StationFloor {
    pub step_label: Label,
    pub station_state: StationState,
    /// The belt before the station.
    pub belt_state: BeltState,
    /// Oldest entry first; the first `places` are in work, the rest wait on the belt.
    pub floor_work_items: Vec<FloorWorkItem>,
    /// Items lacking a merge request or a reviewer the step requires.
    pub work_item_count_lacking_requirement: u32,
}

/// The stations of a line, one per step, in order.
pub fn station_floors(positioned_floor: &PositionedFloor, line_index: usize) -> Vec<StationFloor> {
    (0..positioned_floor.floor_configuration.lines[line_index]
        .steps
        .len())
        .map(|step_index| {
            station_floor(
                positioned_floor,
                StepAddress {
                    line_index,
                    step_index,
                },
            )
        })
        .collect()
}

fn station_floor(positioned_floor: &PositionedFloor, step_address: StepAddress) -> StationFloor {
    let station_state: StationState = station_state_at(positioned_floor, step_address);
    let floor_work_items: Vec<FloorWorkItem> = floor_work_items(positioned_floor, step_address);
    StationFloor {
        step_label: step_address
            .step_in(positioned_floor.floor_configuration)
            .label
            .clone(),
        station_state,
        belt_state: belt_state(station_state),
        work_item_count_lacking_requirement: work_item_count_lacking_requirement(&floor_work_items),
        floor_work_items,
    }
}

fn station_state_at(positioned_floor: &PositionedFloor, step_address: StepAddress) -> StationState {
    let is_first_station: bool = step_address.step_index == 0;
    let stored_work_item_count: usize = if is_first_station {
        stored_work_item_count(positioned_floor, step_address.line_index)
    } else {
        0
    };
    let next_station_load: Option<StationLoad> =
        next_step(positioned_floor.floor_configuration, step_address)
            .map(|next_step_address| station_load(positioned_floor, next_step_address));
    station_state(
        station_load(positioned_floor, step_address),
        next_station_load,
        stored_work_item_count,
    )
}

/// The items of a station, the oldest entry first.
fn floor_work_items(
    positioned_floor: &PositionedFloor,
    step_address: StepAddress,
) -> Vec<FloorWorkItem> {
    work_items_with_place(
        work_items_at_step(positioned_floor, step_address).collect(),
        step_address
            .step_in(positioned_floor.floor_configuration)
            .places,
    )
    .into_iter()
    .map(|(work_item_at_step, work_item_place)| {
        floor_work_item(positioned_floor, &work_item_at_step, work_item_place)
    })
    .collect()
}

fn work_item_count_lacking_requirement(floor_work_items: &[FloorWorkItem]) -> u32 {
    floor_work_items
        .iter()
        .filter(|floor_work_item| {
            floor_work_item
                .work_item_warnings
                .iter()
                .any(WorkItemWarning::is_missing_requirement)
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::FloorSnapshot;
    use crate::line_floor::LineFloor;
    use crate::line_floor::storage_floor::StorageFloor;
    use crate::line_floor::work_item_age::AgeTone;
    use crate::line_floor::work_item_place::WorkItemPlace;
    use crate::test_fixtures::*;
    use factory_domain::label_change::LabelChange;
    use factory_domain::synced_floor::SyncedFloor;
    use factory_domain::work_item::WorkItem;

    /// One work item at the last step of `spec`, and two at the first of `dev`, which has one place.
    fn floor_with_a_bottleneck() -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_work_items(&[
                work_item(1).labelled(&["spec::draft"]),
                work_item(2).labelled(&["dev::doing"]),
                work_item(3).labelled(&["dev::doing"]),
            ]),
        )
    }

    #[test]
    fn a_line_feeding_a_bottleneck_is_blocked() {
        let floor_snapshot: FloorSnapshot = floor_with_a_bottleneck();
        let draft_station: &StationFloor = &floor_snapshot.line_floors[0].station_floors[0];
        assert_eq!(draft_station.station_state, StationState::Blocked);
        assert_eq!(draft_station.belt_state, BeltState::Moving);
    }

    #[test]
    fn the_belt_before_a_bottleneck_is_stopped() {
        let floor_snapshot: FloorSnapshot = floor_with_a_bottleneck();
        let doing_station: &StationFloor = &floor_snapshot.line_floors[1].station_floors[0];
        assert_eq!(doing_station.station_state, StationState::Bottleneck);
        assert_eq!(doing_station.belt_state, BeltState::Stopped);
    }

    #[test]
    fn a_station_after_a_bottleneck_is_starved() {
        assert_eq!(
            floor_with_a_bottleneck().line_floors[1].station_floors[1].station_state,
            StationState::Starved
        );
    }

    /// Two work items in the storage of `dev`, and one that carries its label but has started.
    fn floor_with_stored_work_items() -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_work_items(&[
                work_item(1).labelled(&["dev::backlog"]),
                work_item(2).labelled(&["dev::backlog", "priority::1"]),
                work_item(3).labelled(&["dev::backlog", "dev::review"]),
            ]),
        )
    }

    #[test]
    fn the_work_items_not_started_are_in_the_storage_of_their_line() {
        let floor_snapshot: FloorSnapshot = floor_with_stored_work_items();
        let storage_floor: Option<&StorageFloor> =
            floor_snapshot.line_floors[1].storage_floor.as_ref();
        let storage_floor: &StorageFloor = storage_floor.unwrap();
        assert_eq!(storage_floor.work_item_count, 2);
        assert!(!storage_floor.overflowing);
        assert_eq!(work_item_ids(&storage_floor.stored_work_items), vec![2, 1]);
    }

    #[test]
    fn an_empty_first_station_is_idle_while_the_storage_holds_work_items() {
        assert_eq!(
            floor_with_stored_work_items().line_floors[1].station_floors[0].station_state,
            StationState::Idle
        );
    }

    #[test]
    fn a_started_work_item_is_at_its_station_even_with_the_storage_label() {
        assert_eq!(
            floor_with_stored_work_items().line_floors[1].station_floors[1].floor_work_items[0]
                .work_item_id,
            3
        );
    }

    #[test]
    fn a_line_without_a_storage_shows_none() {
        assert_eq!(
            floor_with_stored_work_items().line_floors[0].storage_floor,
            None
        );
    }

    #[test]
    fn a_stored_work_item_is_not_off_the_floor() {
        assert_eq!(floor_with_stored_work_items().off_floor_work_item_count, 0);
    }

    #[test]
    fn a_full_storage_neither_blocks_the_feeding_line_nor_makes_a_bottleneck() {
        let mut work_items: Vec<WorkItem> = vec![
            work_item(1).labelled(&["spec::draft"]),
            work_item(2).labelled(&["dev::doing"]),
        ];
        work_items
            .extend((10..15).map(|stored_id| work_item(stored_id).labelled(&["dev::backlog"])));
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_work_items(&work_items),
        );
        let [spec_floor, dev_floor, _]: &[LineFloor] = floor_snapshot.line_floors.as_slice() else {
            panic!("the floor has three lines");
        };
        assert!(dev_floor.storage_floor.as_ref().unwrap().overflowing);
        assert_eq!(
            spec_floor.station_floors[0].station_state,
            StationState::Running
        );
        assert_eq!(
            dev_floor.station_floors[0].station_state,
            StationState::Running
        );
    }

    fn floor_with_label_changes(
        work_items: &[WorkItem],
        label_changes: &[LabelChange],
    ) -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                label_changes: label_changes.to_vec(),
                ..synced_work_items(work_items)
            },
        )
    }

    /// Work item 2 entered the only place of `dev::doing` a day before work item 1.
    fn floor_with_a_waiting_work_item() -> FloorSnapshot {
        floor_with_label_changes(
            &[
                work_item(1).labelled(&["dev::doing"]),
                work_item(2).labelled(&["dev::doing"]),
            ],
            &[
                added(1, "dev::doing", december(10)),
                added(2, "dev::doing", december(9)),
            ],
        )
    }

    #[test]
    fn the_work_item_that_entered_first_is_in_work_while_the_next_waits() {
        let floor_snapshot: FloorSnapshot = floor_with_a_waiting_work_item();
        let ids_and_places: Vec<(i64, WorkItemPlace)> = floor_snapshot.line_floors[1]
            .station_floors[0]
            .floor_work_items
            .iter()
            .map(|floor_work_item| {
                (
                    floor_work_item.work_item_id,
                    floor_work_item.work_item_place,
                )
            })
            .collect();
        assert_eq!(
            ids_and_places,
            vec![(2, WorkItemPlace::InWork), (1, WorkItemPlace::Waiting)]
        );
    }

    #[test]
    fn a_work_item_tells_its_working_days_in_the_step() {
        let floor_snapshot: FloorSnapshot = floor_with_a_waiting_work_item();
        let oldest_floor_work_item: &FloorWorkItem =
            &floor_snapshot.line_floors[1].station_floors[0].floor_work_items[0];
        assert_eq!(oldest_floor_work_item.days_in_step, 2.0);
        assert_eq!(oldest_floor_work_item.age_tone, AgeTone::Within);
    }

    #[test]
    fn a_work_item_with_two_step_labels_appears_once_with_a_warning() {
        let floor_snapshot: FloorSnapshot = floor_with_label_changes(
            &[work_item(1).labelled(&["spec::draft", "dev::doing"])],
            &[
                added(1, "spec::draft", december(8)),
                added(1, "dev::doing", december(9)),
            ],
        );
        assert!(
            floor_snapshot.line_floors[0].station_floors[0]
                .floor_work_items
                .is_empty()
        );
        assert_eq!(
            floor_snapshot.line_floors[1].station_floors[0].floor_work_items[0].work_item_warnings,
            vec![WorkItemWarning::SeveralSteps]
        );
    }

    /// The station of `dev::review`, which requires a merge request and a reviewer. Work item 1 has two merge requests, one
    /// of them without a reviewer; 2 has a reviewed one; 3 has only an abandoned one.
    fn review_station() -> StationFloor {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                merge_requests: vec![
                    merge_request(10)
                        .of_work_item(1)
                        .in_repository("api")
                        .reviewed_by("ak"),
                    merge_request(11)
                        .of_work_item(1)
                        .in_repository("connectors"),
                    merge_request(20)
                        .of_work_item(2)
                        .in_repository("web")
                        .reviewed_by("lm"),
                    merge_request(30)
                        .of_work_item(3)
                        .in_repository("web")
                        .reviewed_by("cm")
                        .abandoned(),
                ],
                ..synced_work_items(&[
                    work_item(1).labelled(&["dev::review"]),
                    work_item(2).labelled(&["dev::review"]),
                    work_item(3).labelled(&["dev::review"]),
                ])
            },
        );
        floor_snapshot.line_floors[1].station_floors[1].clone()
    }

    #[test]
    fn a_station_counts_its_work_items_lacking_a_requirement() {
        assert_eq!(review_station().work_item_count_lacking_requirement, 2);
    }

    #[test]
    fn a_merge_request_without_reviewer_gets_a_warning_naming_its_repository() {
        let floor_work_item: &FloorWorkItem = &review_station().floor_work_items[0];
        assert_eq!(floor_work_item.work_item_merge_requests.len(), 2);
        assert_eq!(
            floor_work_item.work_item_warnings,
            vec![WorkItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
    }

    #[test]
    fn a_work_item_whose_merge_request_is_reviewed_has_no_warning() {
        assert!(
            review_station().floor_work_items[1]
                .work_item_warnings
                .is_empty()
        );
    }

    #[test]
    fn an_abandoned_merge_request_is_ignored() {
        let floor_work_item: &FloorWorkItem = &review_station().floor_work_items[2];
        assert_eq!(
            floor_work_item.work_item_warnings,
            vec![WorkItemWarning::NoMergeRequest]
        );
        assert!(floor_work_item.work_item_merge_requests.is_empty());
    }
}
