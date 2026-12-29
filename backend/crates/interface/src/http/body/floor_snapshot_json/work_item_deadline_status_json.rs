use factory_domain::computed::deadline_of_work_item::WorkItemDeadlineStatus;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "WorkItemDeadlineStatus")]
pub enum WorkItemDeadlineStatusJson {
    /// The deadline is past.
    Late,
    /// Fewer working days remain than the expected working days still ahead.
    AtRisk,
    OnTrack,
    /// The work item has no due date and no iteration end date.
    NoDeadline,
}

impl From<WorkItemDeadlineStatus> for WorkItemDeadlineStatusJson {
    fn from(work_item_deadline_status: WorkItemDeadlineStatus) -> Self {
        match work_item_deadline_status {
            WorkItemDeadlineStatus::Late => Self::Late,
            WorkItemDeadlineStatus::AtRisk => Self::AtRisk,
            WorkItemDeadlineStatus::OnTrack => Self::OnTrack,
            WorkItemDeadlineStatus::NoDeadline => Self::NoDeadline,
        }
    }
}
