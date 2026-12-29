use factory_domain::computed::served_floor::floor_work_item::{
    FloorWorkItem, WorkItemMergeRequest,
};
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::work_item_age_json::AgeToneJson;
use crate::http::body::floor_snapshot_json::work_item_deadline_status_json::WorkItemDeadlineStatusJson;
use crate::http::body::floor_snapshot_json::work_item_place_json::WorkItemPlaceJson;
use crate::http::body::floor_snapshot_json::work_item_warnings_json::WorkItemWarningJson;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "FloorWorkItem")]
pub struct FloorWorkItemJson {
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
    /// Working days since the item entered the step.
    pub days_in_step: f64,
    pub expected_days: f64,
    pub age_tone: AgeToneJson,
    pub work_item_deadline_status: WorkItemDeadlineStatusJson,
    pub work_item_warnings: Vec<WorkItemWarningJson>,
    pub work_item_place: WorkItemPlaceJson,
    pub work_item_merge_requests: Vec<WorkItemMergeRequestJson>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "WorkItemMergeRequest")]
pub struct WorkItemMergeRequestJson {
    pub repository: String,
    pub web_url: String,
    pub reviewers: Vec<String>,
}

impl From<FloorWorkItem> for FloorWorkItemJson {
    fn from(floor_work_item: FloorWorkItem) -> Self {
        let FloorWorkItem {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            feature_ids,
            client_key,
            days_in_step,
            expected_days,
            age_tone,
            work_item_deadline_status,
            work_item_warnings,
            work_item_place,
            work_item_merge_requests,
        }: FloorWorkItem = floor_work_item;
        Self {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            feature_ids,
            client_key,
            days_in_step,
            expected_days,
            age_tone: AgeToneJson::from(age_tone),
            work_item_deadline_status: WorkItemDeadlineStatusJson::from(work_item_deadline_status),
            work_item_warnings: work_item_warnings
                .into_iter()
                .map(WorkItemWarningJson::from)
                .collect(),
            work_item_place: WorkItemPlaceJson::from(work_item_place),
            work_item_merge_requests: work_item_merge_requests
                .into_iter()
                .map(WorkItemMergeRequestJson::from)
                .collect(),
        }
    }
}

impl From<WorkItemMergeRequest> for WorkItemMergeRequestJson {
    fn from(work_item_merge_request: WorkItemMergeRequest) -> Self {
        let WorkItemMergeRequest {
            repository,
            web_url,
            reviewers,
        }: WorkItemMergeRequest = work_item_merge_request;
        Self {
            repository,
            web_url,
            reviewers,
        }
    }
}
