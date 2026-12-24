//! A station of a line: its state, the belt before it and its items.

use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::floor_item::{FloorItem, floor_item};
use crate::line_floor::item_place::items_with_place;
use crate::line_floor::item_warnings::ItemWarning;
use crate::line_floor::station_load::station_load;
use crate::line_floor::station_state::{BeltState, StationState, belt_state, station_state};
use crate::line_floor::storage_floor::stored_work_item_count;
use crate::line_floor::work_item_at_step::{WorkItemAtStep, work_items_at_step};
use crate::next_step::next_step;
use crate::positioned_factory::PositionedFactory;
use crate::step_address::StepAddress;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StationFloor {
    pub step_label: String,
    pub state: StationState,
    /// The belt before the station.
    pub belt: BeltState,
    /// Oldest entry first; the first `places` are in work, the rest wait on the belt.
    pub items: Vec<FloorItem>,
    /// Items lacking a merge request or a reviewer the step requires.
    pub lacking_requirement: u32,
}

/// The stations of a line, one per step, in order.
pub fn station_floors(
    positioned_factory: &PositionedFactory,
    line_index: usize,
) -> Vec<StationFloor> {
    (0..positioned_factory.factory.lines[line_index].steps.len())
        .map(|step_index| {
            station_floor(
                positioned_factory,
                StepAddress {
                    line_index,
                    step_index,
                },
            )
        })
        .collect()
}

fn station_floor(
    positioned_factory: &PositionedFactory,
    step_address: StepAddress,
) -> StationFloor {
    let station_state = station_state_at(positioned_factory, step_address);
    let floor_items = floor_items(positioned_factory, step_address);
    StationFloor {
        step_label: step_address
            .step_in(positioned_factory.factory)
            .label
            .clone(),
        state: station_state,
        belt: belt_state(station_state),
        lacking_requirement: item_count_lacking_requirement(&floor_items),
        items: floor_items,
    }
}

fn station_state_at(
    positioned_factory: &PositionedFactory,
    step_address: StepAddress,
) -> StationState {
    let is_first_station = step_address.step_index == 0;
    let stored_work_item_count = if is_first_station {
        stored_work_item_count(positioned_factory, step_address.line_index)
    } else {
        0
    };
    let next_station_load = next_step(positioned_factory.factory, step_address)
        .map(|next_step_address| station_load(positioned_factory, next_step_address));
    station_state(
        station_load(positioned_factory, step_address),
        next_station_load,
        stored_work_item_count,
    )
}

/// The items of a station, the oldest entry first.
fn floor_items(
    positioned_factory: &PositionedFactory,
    step_address: StepAddress,
) -> Vec<FloorItem> {
    let entered_at_and_id = |work_item_at_step: &WorkItemAtStep| {
        let work_item_id = work_item_at_step.work_item_with_history.work_item.id;
        (work_item_at_step.entered_at, work_item_id)
    };
    items_with_place(
        work_items_at_step(positioned_factory, step_address).collect(),
        entered_at_and_id,
        step_address.step_in(positioned_factory.factory).places,
    )
    .into_iter()
    .map(|(work_item_at_step, item_place)| {
        floor_item(positioned_factory, &work_item_at_step, item_place)
    })
    .collect()
}

fn item_count_lacking_requirement(floor_items: &[FloorItem]) -> u32 {
    floor_items
        .iter()
        .filter(|floor_item| {
            floor_item
                .warnings
                .iter()
                .any(ItemWarning::is_missing_requirement)
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot_fixtures::snapshot;
    use crate::line_floor::item_age::AgeTone;
    use crate::line_floor::item_place::ItemPlace;
    use crate::test_fixtures::{added, december, merge_request, work_item};

    #[test]
    fn line_feeding_a_bottleneck_is_blocked() {
        let work_items = [
            work_item(1, &["spec::draft"]),
            work_item(2, &["dev::doing"]),
            work_item(3, &["dev::doing"]),
        ];
        let floor = snapshot(&work_items, &[], &[]);
        let spec = &floor.lines[0].stations[0];
        let doing = &floor.lines[1].stations[0];
        assert_eq!(spec.state, StationState::Blocked);
        assert_eq!(spec.belt, BeltState::Moving);
        assert_eq!(doing.state, StationState::Bottleneck);
        assert_eq!(doing.belt, BeltState::Stopped);
        assert_eq!(floor.lines[1].stations[1].state, StationState::Starved);
    }

    #[test]
    fn stored_items_fill_the_storage_and_leave_the_first_station_idle() {
        let work_items = [
            work_item(1, &["dev::backlog"]),
            work_item(2, &["dev::backlog", "priority::1"]),
            work_item(3, &["dev::backlog", "dev::review"]),
        ];
        let floor = snapshot(&work_items, &[], &[]);
        let dev = &floor.lines[1];
        let storage = dev.storage.as_ref().unwrap();
        assert_eq!((storage.count, storage.overflowing), (2, false));
        assert_eq!(
            storage
                .items
                .iter()
                .map(|stored_item| stored_item.work_item_id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(dev.stations[0].state, StationState::Idle);
        assert_eq!(dev.stations[1].items[0].work_item_id, 3);
        assert_eq!(floor.lines[0].storage, None);
        assert_eq!(floor.off_floor, 0);
    }

    #[test]
    fn a_full_storage_neither_blocks_the_feeding_line_nor_makes_a_bottleneck() {
        let mut work_items = vec![
            work_item(1, &["spec::draft"]),
            work_item(2, &["dev::doing"]),
        ];
        work_items.extend((10..15).map(|id| work_item(id, &["dev::backlog"])));
        let floor = snapshot(&work_items, &[], &[]);
        assert_eq!(floor.lines[0].stations[0].state, StationState::Running);
        assert_eq!(floor.lines[1].stations[0].state, StationState::Running);
        assert!(floor.lines[1].storage.as_ref().unwrap().overflowing);
    }

    #[test]
    fn items_in_work_and_waiting_by_entry_time() {
        let work_items = [work_item(1, &["dev::doing"]), work_item(2, &["dev::doing"])];
        let label_changes = [
            added(1, "dev::doing", december(10)),
            added(2, "dev::doing", december(9)),
        ];
        let floor = snapshot(&work_items, &label_changes, &[]);
        let doing = &floor.lines[1].stations[0];
        let order: Vec<(i64, ItemPlace)> = doing
            .items
            .iter()
            .map(|floor_item| (floor_item.work_item_id, floor_item.place))
            .collect();
        assert_eq!(order, vec![(2, ItemPlace::InWork), (1, ItemPlace::Waiting)]);
        assert_eq!(doing.items[0].days_in_step, 2.0);
        assert_eq!(doing.items[0].tone, AgeTone::Within);
    }

    #[test]
    fn item_with_two_step_labels_appears_once_with_a_warning() {
        let work_items = [work_item(1, &["spec::draft", "dev::doing"])];
        let label_changes = [
            added(1, "spec::draft", december(8)),
            added(1, "dev::doing", december(9)),
        ];
        let floor = snapshot(&work_items, &label_changes, &[]);
        assert!(floor.lines[0].stations[0].items.is_empty());
        assert_eq!(
            floor.lines[1].stations[0].items[0].warnings,
            vec![ItemWarning::SeveralSteps]
        );
    }

    #[test]
    fn requirement_counts_and_closed_merge_requests_ignored() {
        let work_items = [
            work_item(1, &["dev::review"]),
            work_item(2, &["dev::review"]),
            work_item(3, &["dev::review"]),
        ];
        let mut abandoned = merge_request(30, 3, "web", &["cm"]);
        abandoned.state = "closed".to_string();
        let merge_requests = [
            merge_request(10, 1, "api", &["ak"]),
            merge_request(11, 1, "connectors", &[]),
            merge_request(20, 2, "web", &["lm"]),
            abandoned,
        ];
        let floor = snapshot(&work_items, &[], &merge_requests);
        let review = &floor.lines[1].stations[1];
        assert_eq!(review.lacking_requirement, 2);
        assert_eq!(review.items[0].merge_requests.len(), 2);
        assert_eq!(
            review.items[0].warnings,
            vec![ItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
        assert!(review.items[1].warnings.is_empty());
        assert_eq!(review.items[2].warnings, vec![ItemWarning::NoMergeRequest]);
        assert!(review.items[2].merge_requests.is_empty());
    }
}
