//! An item at a station, as the floor shows it: what its work item says, how late it is, its warnings and its merge requests.

use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::step_plan::StepPlan;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use serde::Serialize;
use ts_rs::TS;

use crate::computed::age_of_work_item::{AgeTone, WorkItemAge};
use crate::computed::deadline_of_work_item::{WorkItemDeadlineStatus, work_item_deadline_status};
use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::stations::work_item_at_step::WorkItemAtStep;
use crate::computed::stations::work_item_place::WorkItemPlace;
use crate::computed::warnings_of_work_item::{WorkItemWarning, work_item_warnings};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FloorWorkItem {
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
    pub age_tone: AgeTone,
    pub work_item_deadline_status: WorkItemDeadlineStatus,
    pub work_item_warnings: Vec<WorkItemWarning>,
    pub work_item_place: WorkItemPlace,
    pub work_item_merge_requests: Vec<WorkItemMergeRequest>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct WorkItemMergeRequest {
    pub repository: String,
    pub web_url: String,
    pub reviewers: Vec<String>,
}

pub fn floor_work_item(
    positioned_floor: &PositionedFloor,
    work_item_at_step: &WorkItemAtStep,
    work_item_place: WorkItemPlace,
) -> FloorWorkItem {
    let work_item_with_history: &WorkItemWithHistory<'_> = work_item_at_step.work_item_with_history;
    let work_item: &WorkItem = work_item_with_history.work_item;
    let step: &StepPlan = work_item_at_step
        .step_address
        .step_in(positioned_floor.floor_configuration);
    let work_item_age: WorkItemAge = WorkItemAge {
        days_in_step: work_item_at_step.days_in_step(positioned_floor.snapshot_period.now),
        expected_days: step.expected_days,
    };
    FloorWorkItem {
        work_item_id: work_item.id,
        iid: work_item.iid,
        project_path: work_item.project_path.clone(),
        title: work_item.title.clone(),
        web_url: work_item.web_url.clone(),
        assignees: work_item.assignees.clone(),
        feature_ids: work_item_with_history.feature_ids.clone(),
        client_key: work_item_with_history.client_key.map(str::to_string),
        days_in_step: work_item_age.days_in_step,
        expected_days: work_item_age.expected_days,
        age_tone: work_item_age.age_tone(),
        work_item_deadline_status: work_item_deadline_status(positioned_floor, work_item_at_step),
        work_item_warnings: work_item_warnings(positioned_floor, work_item_at_step),
        work_item_place,
        work_item_merge_requests: work_item_with_history
            .merge_requests
            .iter()
            .map(|merge_request: &&MergeRequest| WorkItemMergeRequest {
                repository: merge_request.repository.clone(),
                web_url: merge_request.web_url.clone(),
                reviewers: merge_request.reviewers.clone(),
            })
            .collect(),
    }
}
