//! The factory with every work item in its position: what the lines, their parts and the ore are computed from.

use factory_domain::factory::Factory;

use crate::compiled_checks::CompiledChecks;
use crate::positioned_work_item::PositionedWorkItem;
use crate::snapshot_period::SnapshotPeriod;

/// The configured factory with its work items where they stand in the period of the snapshot.
pub struct PositionedFactory<'a> {
    pub factory: &'a Factory,
    /// The checks of the factory, ready to be applied to the work items.
    pub compiled_checks: CompiledChecks,
    pub positioned_work_items: Vec<PositionedWorkItem<'a>>,
    pub snapshot_period: &'a SnapshotPeriod,
}

impl<'a> PositionedFactory<'a> {
    pub fn new(
        factory: &'a Factory,
        positioned_work_items: Vec<PositionedWorkItem<'a>>,
        snapshot_period: &'a SnapshotPeriod,
    ) -> Self {
        Self {
            factory,
            compiled_checks: CompiledChecks::new(&factory.checks),
            positioned_work_items,
            snapshot_period,
        }
    }
}
