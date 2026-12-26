use serde::Serialize;
use ts_rs::TS;

use crate::label::Label;

/// One stage of a line, identified by a GitLab scoped label.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Step {
    pub name: String,
    pub label: Label,
    /// How many items can be worked on at once; items beyond this wait on the belt.
    pub place_count: u32,
    pub expected_days: f64,
    pub requires: Vec<StepRequirement>,
}

/// Something a work item must have to be in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StepRequirement {
    MergeRequest,
    Reviewer,
}

impl StepRequirement {
    /// The spelling used in the configuration file.
    pub fn from_config_name(name: &str) -> Option<Self> {
        match name {
            "merge_request" => Some(Self::MergeRequest),
            "reviewer" => Some(Self::Reviewer),
            _ => None,
        }
    }
}
