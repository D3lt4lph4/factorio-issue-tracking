//! The floor with every work item in its position: what the lines, their parts and the ore are computed from.

use factory_domain::computed::floor_plan::FloorConfiguration;

use crate::compiled_checks::CompiledChecks;
use crate::positioned_work_item::PositionedWorkItem;
use crate::snapshot_period::SnapshotPeriod;

/// The configured floor with its work items where they stand in the period of the snapshot.
pub struct PositionedFloor<'a> {
    pub floor_configuration: &'a FloorConfiguration,
    /// The checks of the floor, ready to be applied to the work items.
    pub compiled_checks: CompiledChecks,
    pub positioned_work_items: Vec<PositionedWorkItem<'a>>,
    pub snapshot_period: &'a SnapshotPeriod,
}

impl<'a> PositionedFloor<'a> {
    pub fn new(
        floor_configuration: &'a FloorConfiguration,
        positioned_work_items: Vec<PositionedWorkItem<'a>>,
        snapshot_period: &'a SnapshotPeriod,
    ) -> Self {
        Self {
            floor_configuration,
            compiled_checks: CompiledChecks::new(&floor_configuration.checks),
            positioned_work_items,
            snapshot_period,
        }
    }
}
