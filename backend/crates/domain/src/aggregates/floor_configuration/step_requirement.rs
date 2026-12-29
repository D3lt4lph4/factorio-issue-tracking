use serde::Serialize;
use ts_rs::TS;

/// Something a work item must have to be in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StepRequirement {
    MergeRequest,
    Reviewer,
}
