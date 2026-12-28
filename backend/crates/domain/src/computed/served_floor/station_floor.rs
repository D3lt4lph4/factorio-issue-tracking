//! A station of a line: its state, the belt before it and its items.

use crate::computed::stations::station_load::StationLoad;
use crate::computed::stations::work_item_at_step::WorkItemAtStep;
use crate::computed::stations::work_item_place::WorkItemPlace;
use crate::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::step_address::StepAddress;
use crate::computed::served_floor::floor_work_item::{FloorWorkItem, floor_work_item};
use crate::computed::stations::next_step::next_step;
use crate::computed::stations::station_load::station_load;
use crate::computed::stations::station_state::{
    BeltState, StationState, belt_state, station_state,
};
use crate::computed::stations::work_item_at_step::work_items_at_step;
use crate::computed::stations::work_item_place::work_items_with_place;
use crate::computed::stored_work_items::storage_floor::stored_work_item_count;
use crate::computed::warnings_of_work_item::WorkItemWarning;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StationFloor {
    pub step_label: Label,
    pub station_state: StationState,
    /// The belt before the station.
    pub belt_state: BeltState,
    /// Oldest entry first; the first `place_count` are in work, the rest wait on the belt.
    pub floor_work_items: Vec<FloorWorkItem>,
    /// Items lacking a merge request or a reviewer the step requires.
    pub work_item_count_lacking_requirement: u32,
}

/// The stations of a line, one per step, in order.
pub fn station_floors(positioned_floor: &PositionedFloor, line_index: usize) -> Vec<StationFloor> {
    (0..positioned_floor.floor_configuration.lines[line_index]
        .steps
        .len())
        .map(|step_index: usize| {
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
        next_step(positioned_floor.floor_configuration, step_address).map(
            |next_step_address: StepAddress| station_load(positioned_floor, next_step_address),
        );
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
            .place_count,
    )
    .into_iter()
    .map(
        |(work_item_at_step, work_item_place): (WorkItemAtStep<'_>, WorkItemPlace)| {
            floor_work_item(positioned_floor, &work_item_at_step, work_item_place)
        },
    )
    .collect()
}

fn work_item_count_lacking_requirement(floor_work_items: &[FloorWorkItem]) -> u32 {
    floor_work_items
        .iter()
        .filter(|floor_work_item: &&FloorWorkItem| {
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
    use crate::aggregates::synced_work_item::label_change::LabelChange;
    use crate::aggregates::synced_work_item::merge_request::MergeRequest;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::age_of_work_item::AgeTone;
    use crate::computed::served_floor::floor_snapshot::FloorSnapshot;
    use crate::computed::served_floor::floor_work_item::WorkItemMergeRequest;
    use crate::computed::served_floor::line_floor::LineFloor;
    use crate::computed::stations::work_item_place::WorkItemPlace;
    use crate::computed::stored_work_items::storage_floor::StorageFloor;
    use crate::computed::synced_floor::SyncedFloor;
    use crate::test_fixtures::*;

    /// One work item at the last step of `spec`, and two at the first of `dev`, which has one place.
    fn floor_with_a_bottleneck() -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[
                any_work_item().labelled(&["cat::spec", "spec::draft"]),
                any_work_item().labelled(&["cat::dev", "dev::doing"]),
                any_work_item().labelled(&["cat::dev", "dev::doing"]),
            ]),
        )
    }

    #[test]
    fn the_last_station_of_a_line_feeding_a_bottleneck_is_blocked() {
        assert_eq!(
            station_of_step(&floor_with_a_bottleneck(), "spec::draft").station_state,
            StationState::Blocked
        );
    }

    #[test]
    fn the_belt_before_a_blocked_station_keeps_moving() {
        assert_eq!(
            station_of_step(&floor_with_a_bottleneck(), "spec::draft").belt_state,
            BeltState::Moving
        );
    }

    #[test]
    fn a_station_where_as_many_work_items_wait_as_it_has_places_is_a_bottleneck() {
        assert_eq!(
            station_of_step(&floor_with_a_bottleneck(), "dev::doing").station_state,
            StationState::Bottleneck
        );
    }

    #[test]
    fn the_belt_before_a_bottleneck_is_stopped() {
        assert_eq!(
            station_of_step(&floor_with_a_bottleneck(), "dev::doing").belt_state,
            BeltState::Stopped
        );
    }

    #[test]
    fn an_empty_station_after_a_bottleneck_is_starved() {
        assert_eq!(
            station_of_step(&floor_with_a_bottleneck(), "dev::review").station_state,
            StationState::Starved
        );
    }

    const STORED_WITHOUT_PRIORITY_ID: i64 = 1;
    const STORED_WITH_PRIORITY_ID: i64 = 2;
    const STARTED_WITH_STORAGE_LABEL_ID: i64 = 3;

    /// Two work items in the storage of `dev`, which has a capacity of two, and one that carries its label but has started.
    fn floor_with_stored_work_items() -> FloorSnapshot {
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[
                work_item(STORED_WITHOUT_PRIORITY_ID).labelled(&["cat::dev", "dev::backlog"]),
                work_item(STORED_WITH_PRIORITY_ID).labelled(&[
                    "cat::dev",
                    "dev::backlog",
                    "priority::1",
                ]),
                work_item(STARTED_WITH_STORAGE_LABEL_ID).labelled(&[
                    "cat::dev",
                    "dev::backlog",
                    "dev::review",
                ]),
            ]),
        )
    }

    #[test]
    fn the_work_items_not_started_are_in_the_storage_of_their_line() {
        let floor_snapshot: FloorSnapshot = floor_with_stored_work_items();
        let dev_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "dev");
        assert_eq!(
            work_item_ids(
                &dev_line_floor
                    .storage_floor
                    .as_ref()
                    .unwrap()
                    .stored_work_items
            ),
            vec![STORED_WITH_PRIORITY_ID, STORED_WITHOUT_PRIORITY_ID]
        );
    }

    #[test]
    fn a_storage_holding_as_many_work_items_as_its_capacity_does_not_overflow() {
        let floor_snapshot: FloorSnapshot = floor_with_stored_work_items();
        let dev_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "dev");
        let storage_floor: &StorageFloor = dev_line_floor.storage_floor.as_ref().unwrap();
        assert_eq!(Some(storage_floor.work_item_count), storage_floor.capacity);
        assert!(!storage_floor.is_overflowing);
    }

    #[test]
    fn an_empty_first_station_is_idle_while_the_storage_holds_work_items() {
        assert_eq!(
            station_of_step(&floor_with_stored_work_items(), "dev::doing").station_state,
            StationState::Idle
        );
    }

    #[test]
    fn a_started_work_item_is_at_its_station_even_with_the_storage_label() {
        let floor_snapshot: FloorSnapshot = floor_with_stored_work_items();
        assert_eq!(
            work_item_ids(&station_of_step(&floor_snapshot, "dev::review").floor_work_items),
            vec![STARTED_WITH_STORAGE_LABEL_ID]
        );
    }

    #[test]
    fn a_line_without_a_storage_shows_none() {
        assert_eq!(
            line_floor_of(&floor_with_stored_work_items(), "spec").storage_floor,
            None
        );
    }

    #[test]
    fn a_stored_work_item_is_not_off_the_floor() {
        assert_eq!(floor_with_stored_work_items().off_floor_work_item_count, 0);
    }

    #[test]
    fn an_overflowing_storage_neither_blocks_the_feeding_line_nor_makes_a_bottleneck() {
        // The storage of `dev` has a capacity of two.
        const STORED_WORK_ITEM_COUNT: usize = 5;

        let mut work_items: Vec<WorkItem> = vec![
            any_work_item().labelled(&["cat::spec", "spec::draft"]),
            any_work_item().labelled(&["cat::dev", "dev::doing"]),
        ];
        work_items.extend(
            (0..STORED_WORK_ITEM_COUNT)
                .map(|_: usize| any_work_item().labelled(&["cat::dev", "dev::backlog"])),
        );
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&work_items),
        );
        let dev_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "dev");
        assert!(
            dev_line_floor
                .storage_floor
                .as_ref()
                .unwrap()
                .is_overflowing
        );
        assert_eq!(
            station_of_step(&floor_snapshot, "spec::draft").station_state,
            StationState::Running
        );
        assert_eq!(
            station_of_step(&floor_snapshot, "dev::doing").station_state,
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
                ..synced_floor_of(work_items)
            },
        )
    }

    #[test]
    fn the_work_item_that_entered_first_is_in_work_while_the_next_waits() {
        let work_item_entered_next: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::doing"]);
        let work_item_entered_first: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::doing"]);
        let label_changes: [LabelChange; 2] = [
            added(work_item_entered_next.id, "dev::doing", december(10)),
            added(work_item_entered_first.id, "dev::doing", december(9)),
        ];
        let expected_ids_and_places: Vec<(i64, WorkItemPlace)> = vec![
            (work_item_entered_first.id, WorkItemPlace::InWork),
            (work_item_entered_next.id, WorkItemPlace::Waiting),
        ];
        let floor_snapshot: FloorSnapshot = floor_with_label_changes(
            &[work_item_entered_next, work_item_entered_first],
            &label_changes,
        );
        let ids_and_places: Vec<(i64, WorkItemPlace)> =
            station_of_step(&floor_snapshot, "dev::doing")
                .floor_work_items
                .iter()
                .map(|floor_work_item: &FloorWorkItem| {
                    (
                        floor_work_item.work_item_id,
                        floor_work_item.work_item_place,
                    )
                })
                .collect();
        assert_eq!(ids_and_places, expected_ids_and_places);
    }

    /// On Friday 11 December, a work item at `dev::doing`, which expects two days, since Wednesday.
    fn work_item_two_days_at_step() -> FloorWorkItem {
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::doing"]);
        let label_change_on_wednesday: LabelChange = added(work_item.id, "dev::doing", december(9));
        let floor_snapshot: FloorSnapshot =
            floor_with_label_changes(&[work_item], &[label_change_on_wednesday]);
        station_of_step(&floor_snapshot, "dev::doing").floor_work_items[0].clone()
    }

    #[test]
    fn a_work_item_tells_its_working_days_in_the_step() {
        assert_eq!(work_item_two_days_at_step().days_in_step, 2.0);
    }

    #[test]
    fn a_work_item_that_just_used_up_its_expected_time_is_still_within_it() {
        assert_eq!(work_item_two_days_at_step().age_tone, AgeTone::Within);
    }

    /// A work item of the line `dev` carrying the labels `dev::review` and, added a day later, `dev::doing`.
    fn floor_with_a_work_item_with_two_step_labels() -> FloorSnapshot {
        let work_item: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::review", "dev::doing"]);
        let label_changes: [LabelChange; 2] = [
            added(work_item.id, "dev::review", december(8)),
            added(work_item.id, "dev::doing", december(9)),
        ];
        floor_with_label_changes(&[work_item], &label_changes)
    }

    #[test]
    fn a_work_item_with_two_step_labels_is_only_at_the_station_it_entered_last() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_with_two_step_labels();
        let work_item_count_at = |step_label: &str| -> usize {
            station_of_step(&floor_snapshot, step_label)
                .floor_work_items
                .len()
        };
        assert_eq!(work_item_count_at("dev::review"), 0);
        assert_eq!(work_item_count_at("dev::doing"), 1);
    }

    #[test]
    fn a_work_item_with_two_step_labels_is_warned_about() {
        let floor_snapshot: FloorSnapshot = floor_with_a_work_item_with_two_step_labels();
        assert_eq!(
            station_of_step(&floor_snapshot, "dev::doing").floor_work_items[0].work_item_warnings,
            vec![WorkItemWarning::SeveralSteps]
        );
    }

    /// The floor work item of a work item at `dev::review`, which requires a merge request and a reviewer.
    fn in_review_with(merge_requests: Vec<MergeRequest>) -> FloorWorkItem {
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::review"]);
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                merge_requests: merge_requests
                    .into_iter()
                    .map(|merge_request: MergeRequest| merge_request.of_work_item(work_item.id))
                    .collect(),
                ..synced_floor_of(&[work_item])
            },
        );
        station_of_step(&floor_snapshot, "dev::review").floor_work_items[0].clone()
    }

    #[test]
    fn a_station_counts_its_work_items_lacking_a_requirement() {
        let work_item_without_merge_request: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::review"]);
        let work_item_without_reviewer: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::review"]);
        let work_item_lacking_nothing: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::review"]);
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                merge_requests: vec![
                    merge_request_in("connectors").of_work_item(work_item_without_reviewer.id),
                    merge_request_in("web")
                        .of_work_item(work_item_lacking_nothing.id)
                        .reviewed_by("lm"),
                ],
                ..synced_floor_of(&[
                    work_item_without_merge_request,
                    work_item_without_reviewer,
                    work_item_lacking_nothing,
                ])
            },
        );
        assert_eq!(
            station_of_step(&floor_snapshot, "dev::review").work_item_count_lacking_requirement,
            2
        );
    }

    #[test]
    fn a_work_item_lists_all_its_merge_requests() {
        let floor_work_item: FloorWorkItem = in_review_with(vec![
            merge_request_in("api"),
            merge_request_in("connectors"),
        ]);
        let repositories: Vec<&str> = floor_work_item
            .work_item_merge_requests
            .iter()
            .map(|work_item_merge_request: &WorkItemMergeRequest| {
                work_item_merge_request.repository.as_str()
            })
            .collect();
        assert_eq!(repositories, vec!["api", "connectors"]);
    }

    #[test]
    fn a_merge_request_without_reviewer_gets_a_warning_naming_its_repository() {
        let floor_work_item: FloorWorkItem = in_review_with(vec![
            merge_request_in("api").reviewed_by("ak"),
            merge_request_in("connectors"),
        ]);
        assert_eq!(
            floor_work_item.work_item_warnings,
            vec![WorkItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
    }

    #[test]
    fn a_work_item_whose_merge_request_is_reviewed_has_no_warning() {
        let floor_work_item: FloorWorkItem =
            in_review_with(vec![merge_request_in("web").reviewed_by("lm")]);
        assert!(floor_work_item.work_item_warnings.is_empty());
    }

    #[test]
    fn a_work_item_does_not_list_its_abandoned_merge_request() {
        let floor_work_item: FloorWorkItem =
            in_review_with(vec![merge_request_in("web").reviewed_by("cm").abandoned()]);
        assert!(floor_work_item.work_item_merge_requests.is_empty());
    }

    #[test]
    fn a_work_item_with_only_an_abandoned_merge_request_is_warned_that_it_has_none() {
        let floor_work_item: FloorWorkItem =
            in_review_with(vec![merge_request_in("web").reviewed_by("cm").abandoned()]);
        assert_eq!(
            floor_work_item.work_item_warnings,
            vec![WorkItemWarning::NoMergeRequest]
        );
    }
}
