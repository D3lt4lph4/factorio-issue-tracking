//! The floor snapshot as the page draws it: the floors of the lines, the features, the counts and the ore.

pub mod exit_count_json;
pub mod feature_progress_json;
pub mod floor_work_item_json;
pub mod line_floor_json;
pub mod no_line_reason_json;
pub mod ore_patches_json;
pub mod ore_work_item_json;
pub mod parked_tank_floor_json;
pub mod silo_json;
pub mod station_floor_json;
pub mod station_state_json;
pub mod storage_floor_json;
pub mod stray_work_item_json;
pub mod work_item_age_json;
pub mod work_item_deadline_status_json;
pub mod work_item_place_json;
pub mod work_item_warnings_json;

use factory_domain::computed::served_floor::floor_snapshot::FloorSnapshot;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::feature_progress_json::FeatureProgressJson;
use crate::http::body::floor_snapshot_json::line_floor_json::LineFloorJson;
use crate::http::body::floor_snapshot_json::ore_patches_json::OrePatchJson;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "FloorSnapshot")]
pub struct FloorSnapshotJson {
    /// In the order of the configuration.
    pub line_floors: Vec<LineFloorJson>,
    pub feature_progresses: Vec<FeatureProgressJson>,
    /// Released at the end of every line that `ends_at`, together; each line's own count is in its `LineFloor`.
    pub released_work_item_count: u32,
    /// Every open work item, on a line or not.
    pub open_work_item_count: u32,
    /// Open work items set aside in the parked tanks of the lines, all together; they count neither on the lines nor in `off_floor_work_item_count`.
    pub parked_work_item_count: u32,
    /// The strays: the open work items spilled beside their line and those that no line holds, together.
    pub off_floor_work_item_count: u32,
    /// The open work items that no line holds, grouped into patches; empty when the configuration shows no ore.
    pub ore_patches: Vec<OrePatchJson>,
}

impl From<FloorSnapshot> for FloorSnapshotJson {
    fn from(floor_snapshot: FloorSnapshot) -> Self {
        let FloorSnapshot {
            line_floors,
            feature_progresses,
            released_work_item_count,
            open_work_item_count,
            parked_work_item_count,
            off_floor_work_item_count,
            ore_patches,
        }: FloorSnapshot = floor_snapshot;
        Self {
            line_floors: line_floors.into_iter().map(LineFloorJson::from).collect(),
            feature_progresses: feature_progresses
                .into_iter()
                .map(FeatureProgressJson::from)
                .collect(),
            released_work_item_count,
            open_work_item_count,
            parked_work_item_count,
            off_floor_work_item_count,
            ore_patches: ore_patches.into_iter().map(OrePatchJson::from).collect(),
        }
    }
}
