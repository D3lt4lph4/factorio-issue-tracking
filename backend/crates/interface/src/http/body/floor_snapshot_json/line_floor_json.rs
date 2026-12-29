use factory_domain::computed::served_floor::line_floor::LineFloor;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::exit_count_json::ExitCountJson;
use crate::http::body::floor_snapshot_json::parked_tank_floor_json::ParkedFloorJson;
use crate::http::body::floor_snapshot_json::silo_json::SiloJson;
use crate::http::body::floor_snapshot_json::station_floor_json::StationFloorJson;
use crate::http::body::floor_snapshot_json::storage_floor_json::StorageFloorJson;
use crate::http::body::floor_snapshot_json::stray_work_item_json::StrayWorkItemJson;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "LineFloor")]
pub struct LineFloorJson {
    pub key: String,
    /// One per step, in order.
    pub station_floors: Vec<StationFloorJson>,
    /// One per exit, in order.
    pub exit_counts: Vec<ExitCountJson>,
    /// Work items released at the end of this line; always 0 for a line that feeds another.
    pub released_work_item_count: u32,
    /// The rockets of this line, one per iteration, carrying the work items closed after a last step on this line.
    pub silo: SiloJson,
    /// Open work items that this line holds, carrying none of its step, storage, exit and parked labels; the longest
    /// untouched first.
    pub spilled_work_items: Vec<StrayWorkItemJson>,
    /// One per parked tank of this line, in order.
    pub parked_tank_floors: Vec<ParkedFloorJson>,
    /// Items not started, before the first station; `None` when the line has no storage.
    pub storage_floor: Option<StorageFloorJson>,
}

impl From<LineFloor> for LineFloorJson {
    fn from(line_floor: LineFloor) -> Self {
        let LineFloor {
            key,
            station_floors,
            exit_counts,
            released_work_item_count,
            silo,
            spilled_work_items,
            parked_tank_floors,
            storage_floor,
        }: LineFloor = line_floor;
        Self {
            key,
            station_floors: station_floors
                .into_iter()
                .map(StationFloorJson::from)
                .collect(),
            exit_counts: exit_counts.into_iter().map(ExitCountJson::from).collect(),
            released_work_item_count,
            silo: SiloJson::from(silo),
            spilled_work_items: spilled_work_items
                .into_iter()
                .map(StrayWorkItemJson::from)
                .collect(),
            parked_tank_floors: parked_tank_floors
                .into_iter()
                .map(ParkedFloorJson::from)
                .collect(),
            storage_floor: storage_floor.map(StorageFloorJson::from),
        }
    }
}
