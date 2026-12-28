use serde::Serialize;
use ts_rs::TS;

use crate::aggregates::floor_configuration::step_requirement::StepRequirement;
use crate::label::Label;

/// One stage of a line, identified by a GitLab scoped label.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, rename = "Step")]
pub struct StepPlan {
    pub name: String,
    pub label: Label,
    /// How many items can be worked on at once; items beyond this wait on the belt.
    pub place_count: u32,
    pub expected_days: f64,
    pub requires: Vec<StepRequirement>,
}
