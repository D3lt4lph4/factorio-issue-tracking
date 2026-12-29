use factory_domain::computed::served_floor::parked_tank_floor::ParkedFloor;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::stray_work_item_json::StrayWorkItemJson;

/// A parked tank of a line and the open work items set aside in it.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "ParkedFloor")]
pub struct ParkedFloorJson {
    pub name: String,
    pub label: String,
    /// The longest untouched first.
    pub stray_work_items: Vec<StrayWorkItemJson>,
}

impl From<ParkedFloor> for ParkedFloorJson {
    fn from(parked_floor: ParkedFloor) -> Self {
        let ParkedFloor {
            name,
            label,
            stray_work_items,
        }: ParkedFloor = parked_floor;
        Self {
            name,
            label: label.to_string(),
            stray_work_items: stray_work_items
                .into_iter()
                .map(StrayWorkItemJson::from)
                .collect(),
        }
    }
}
