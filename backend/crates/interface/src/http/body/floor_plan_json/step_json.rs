use factory_domain::computed::floor_plan::step_plan::StepPlan;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_configuration_part_json::step_requirement_json::StepRequirementJson;

/// One stage of a line, identified by a GitLab scoped label.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Step")]
pub struct StepJson {
    pub name: String,
    pub label: String,
    /// How many items can be worked on at once; items beyond this wait on the belt.
    pub place_count: u32,
    pub expected_days: f64,
    pub requires: Vec<StepRequirementJson>,
}

impl From<StepPlan> for StepJson {
    fn from(step_plan: StepPlan) -> Self {
        let StepPlan {
            name,
            label,
            place_count,
            expected_days,
            requires,
        }: StepPlan = step_plan;
        Self {
            name,
            label: label.to_string(),
            place_count,
            expected_days,
            requires: requires
                .into_iter()
                .map(StepRequirementJson::from)
                .collect(),
        }
    }
}
