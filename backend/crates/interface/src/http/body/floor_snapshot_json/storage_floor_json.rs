use factory_domain::computed::stored_work_items::storage_floor::{StorageFloor, StoredWorkItem};
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::work_item_warnings_json::WorkItemWarningJson;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "StorageFloor")]
pub struct StorageFloorJson {
    pub name: String,
    pub label: String,
    pub capacity: Option<u32>,
    /// How many items it holds.
    pub work_item_count: u32,
    /// It holds more than its capacity; never when no capacity is set.
    pub is_overflowing: bool,
    /// Highest priority first (items without a priority last), then the longest stored, then by work item id.
    pub stored_work_items: Vec<StoredWorkItemJson>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "StoredWorkItem")]
pub struct StoredWorkItemJson {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    /// Ids of the features the item belongs to; empty when none.
    #[ts(type = "Array<number>")]
    pub feature_ids: Vec<i64>,
    /// The key of the client the item belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client_key: Option<String>,
    /// From the priority label; a lower number comes first. `None` without one.
    pub priority: Option<u32>,
    /// Working days since the item entered the storage.
    pub days_in_storage: f64,
    /// Only failed checks.
    pub work_item_warnings: Vec<WorkItemWarningJson>,
}

impl From<StorageFloor> for StorageFloorJson {
    fn from(storage_floor: StorageFloor) -> Self {
        let StorageFloor {
            name,
            label,
            capacity,
            work_item_count,
            is_overflowing,
            stored_work_items,
        }: StorageFloor = storage_floor;
        Self {
            name,
            label: label.to_string(),
            capacity,
            work_item_count,
            is_overflowing,
            stored_work_items: stored_work_items
                .into_iter()
                .map(StoredWorkItemJson::from)
                .collect(),
        }
    }
}

impl From<StoredWorkItem> for StoredWorkItemJson {
    fn from(stored_work_item: StoredWorkItem) -> Self {
        let StoredWorkItem {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            feature_ids,
            client_key,
            priority,
            days_in_storage,
            work_item_warnings,
        }: StoredWorkItem = stored_work_item;
        Self {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            feature_ids,
            client_key,
            priority,
            days_in_storage,
            work_item_warnings: work_item_warnings
                .into_iter()
                .map(WorkItemWarningJson::from)
                .collect(),
        }
    }
}
