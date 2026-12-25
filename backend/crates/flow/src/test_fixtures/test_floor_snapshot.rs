use factory_domain::factory::Factory;
use factory_domain::synced_factory::SyncedFactory;
use factory_domain::work_item::WorkItem;

use crate::floor_snapshot::{FloorSnapshot, floor_snapshot};
use crate::line_floor::floor_item::FloorItem;
use crate::line_floor::silo::RocketItem;
use crate::line_floor::storage_floor::StoredItem;
use crate::positioned_factory::PositionedFactory;
use crate::positioned_work_item::positioned_work_items;
use crate::snapshot_period::SnapshotPeriod;
use crate::stray_item::StrayItem;
use crate::test_fixtures::{december, everything_until};
use crate::work_item_with_history::work_items_with_history;

/// These work items synced alone: no label change, merge request nor feature.
pub fn synced_work_items(work_items: &[WorkItem]) -> SyncedFactory {
    SyncedFactory {
        work_items: work_items.to_vec(),
        ..SyncedFactory::default()
    }
}

/// The floor on Friday 11 December, counting everything ever released.
pub fn floor_snapshot_of(factory: &Factory, synced_factory: &SyncedFactory) -> FloorSnapshot {
    floor_snapshot(factory, synced_factory, &everything_until(december(11)))
}

pub fn positioned_factory<'a>(
    factory: &'a Factory,
    synced_factory: &'a SyncedFactory,
    snapshot_period: &'a SnapshotPeriod,
) -> PositionedFactory<'a> {
    let work_items_with_history = work_items_with_history(factory, synced_factory);
    let positioned_work_items = positioned_work_items(
        factory,
        work_items_with_history,
        snapshot_period.released_since,
    );
    PositionedFactory::new(factory, positioned_work_items, snapshot_period)
}

/// A work item as one part of the floor lists it.
pub trait HasWorkItemId {
    fn work_item_id(&self) -> i64;
}

impl HasWorkItemId for FloorItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

impl HasWorkItemId for StoredItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

impl HasWorkItemId for StrayItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

impl HasWorkItemId for RocketItem {
    fn work_item_id(&self) -> i64 {
        self.work_item_id
    }
}

/// In the order listed.
pub fn work_item_ids<T: HasWorkItemId>(listed_items: &[T]) -> Vec<i64> {
    listed_items.iter().map(T::work_item_id).collect()
}

/// Those spilled beside the line of that index.
pub fn spilled_work_item_ids(floor_snapshot: &FloorSnapshot, line_index: usize) -> Vec<i64> {
    work_item_ids(&floor_snapshot.line_floors[line_index].spilled_items)
}
