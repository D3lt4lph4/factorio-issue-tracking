use factory_domain::computed::warnings_of_work_item::WorkItemWarning;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "WorkItemWarning")]
pub enum WorkItemWarningJson {
    /// The item carries two or more step labels.
    SeveralSteps,
    CheckFailed {
        check_name: String,
    },
    /// The step requires a merge request and the item has none.
    NoMergeRequest,
    /// The step requires a reviewer and this merge request of the item has none.
    NoReviewer {
        repository: String,
    },
    /// The item has neither a due date nor an iteration.
    NoDueDate,
}

impl From<WorkItemWarning> for WorkItemWarningJson {
    fn from(work_item_warning: WorkItemWarning) -> Self {
        match work_item_warning {
            WorkItemWarning::SeveralSteps => Self::SeveralSteps,
            WorkItemWarning::CheckFailed { check_name } => Self::CheckFailed { check_name },
            WorkItemWarning::NoMergeRequest => Self::NoMergeRequest,
            WorkItemWarning::NoReviewer { repository } => Self::NoReviewer { repository },
            WorkItemWarning::NoDueDate => Self::NoDueDate,
        }
    }
}
