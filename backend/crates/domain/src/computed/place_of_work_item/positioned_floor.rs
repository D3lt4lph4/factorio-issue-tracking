//! The floor with every work item in its position: what the lines, their parts and the ore are computed from.

use crate::computed::floor_plan::FloorConfiguration;

use crate::computed::declared_rules_on_texts::CompiledChecks;
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::computed::served_floor::snapshot_period::SnapshotPeriod;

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
