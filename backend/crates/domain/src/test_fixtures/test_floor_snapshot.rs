use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use crate::computed::synced_floor::SyncedFloor;

use crate::computed::ore_patches::ore_work_item::OreWorkItem;
use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::positioned_work_item::positioned_work_items;
use crate::computed::place_of_work_item::stray_work_item::StrayWorkItem;
use crate::computed::place_of_work_item::work_item_with_history::work_items_with_history;
use crate::computed::rockets_of_line::RocketWorkItem;
use crate::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use crate::computed::served_floor::floor_work_item::FloorWorkItem;
use crate::computed::served_floor::line_floor::LineFloor;
use crate::computed::served_floor::snapshot_period::SnapshotPeriod;
use crate::computed::served_floor::station_floor::StationFloor;
use crate::computed::stored_work_items::storage_floor::StoredWorkItem;
use crate::test_fixtures::{december, everything_until};

/// These work items synced alone: no label change, merge request nor feature.
pub fn synced_floor_of(work_items: &[WorkItem]) -> SyncedFloor {
    SyncedFloor {
        work_items: work_items.to_vec(),
        ..SyncedFloor::default()
    }
}

/// The floor on Friday 11 December, counting everything ever released.
pub fn floor_snapshot_of(
    floor_configuration: &FloorConfiguration,
    synced_floor: &SyncedFloor,
) -> FloorSnapshot {
    floor_snapshot(
        floor_configuration,
        synced_floor,
        &everything_until(december(11)),
    )
}

pub fn positioned_floor<'a>(
    floor_configuration: &'a FloorConfiguration,
    synced_floor: &'a SyncedFloor,
    snapshot_period: &'a SnapshotPeriod,
) -> PositionedFloor<'a> {
    let work_items_with_history: Vec<WorkItemWithHistory<'_>> =
        work_items_with_history(floor_configuration, synced_floor);
    let positioned_work_items: Vec<PositionedWorkItem<'_>> = positioned_work_items(
        floor_configuration,
        work_items_with_history,
        snapshot_period.released_since,
    );
    PositionedFloor::new(floor_configuration, positioned_work_items, snapshot_period)
}

/// A work item as one part of the floor lists it.
pub trait HasWorkItemId {
    fn work_item_id(&self) -> i64;
}

impl HasWorkItemId for FloorWorkItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

impl HasWorkItemId for StoredWorkItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

impl HasWorkItemId for StrayWorkItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

impl HasWorkItemId for OreWorkItem {
    fn work_item_id(&self) -> i64 {
        self.stray_work_item.work_item_id
    }
}

impl HasWorkItemId for RocketWorkItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

/// In the order listed.
pub fn work_item_ids<T: HasWorkItemId>(listed_work_items: &[T]) -> Vec<i64> {
    listed_work_items.iter().map(T::work_item_id).collect()
}

/// Those spilled beside the line of that key.
pub fn spilled_work_item_ids(floor_snapshot: &FloorSnapshot, line_key: &str) -> Vec<i64> {
    work_item_ids(&line_floor_of(floor_snapshot, line_key).spilled_work_items)
}

pub fn line_floor_of<'a>(floor_snapshot: &'a FloorSnapshot, line_key: &str) -> &'a LineFloor {
    floor_snapshot
        .line_floors
        .iter()
        .find(|line_floor: &&LineFloor| line_floor.key == line_key)
        .unwrap()
}

/// The station of the line at the step of that label.
pub fn station_at<'a>(line_floor: &'a LineFloor, step_label: &str) -> &'a StationFloor {
    line_floor
        .station_floors
        .iter()
        .find(|station_floor: &&StationFloor| station_floor.step_label.as_str() == step_label)
        .unwrap()
}

/// The station of the step of that label, on a floor where only one line has it.
pub fn station_of_step<'a>(
    floor_snapshot: &'a FloorSnapshot,
    step_label: &str,
) -> &'a StationFloor {
    floor_snapshot
        .line_floors
        .iter()
        .flat_map(|line_floor: &LineFloor| &line_floor.station_floors)
        .find(|station_floor: &&StationFloor| station_floor.step_label.as_str() == step_label)
        .unwrap()
}
