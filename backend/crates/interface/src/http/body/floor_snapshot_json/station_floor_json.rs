use factory_domain::computed::served_floor::station_floor::StationFloor;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::floor_work_item_json::FloorWorkItemJson;
use crate::http::body::floor_snapshot_json::station_state_json::{BeltStateJson, StationStateJson};

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "StationFloor")]
pub struct StationFloorJson {
    pub step_label: String,
    pub station_state: StationStateJson,
    /// The belt before the station.
    pub belt_state: BeltStateJson,
    /// Oldest entry first; the first `place_count` are in work, the rest wait on the belt.
    pub floor_work_items: Vec<FloorWorkItemJson>,
    /// Items lacking a merge request or a reviewer the step requires.
    pub work_item_count_lacking_requirement: u32,
}

impl From<StationFloor> for StationFloorJson {
    fn from(station_floor: StationFloor) -> Self {
        let StationFloor {
            step_label,
            station_state,
            belt_state,
            floor_work_items,
            work_item_count_lacking_requirement,
        }: StationFloor = station_floor;
        Self {
            step_label: step_label.to_string(),
            station_state: StationStateJson::from(station_state),
            belt_state: BeltStateJson::from(belt_state),
            floor_work_items: floor_work_items
                .into_iter()
                .map(FloorWorkItemJson::from)
                .collect(),
            work_item_count_lacking_requirement,
        }
    }
}
