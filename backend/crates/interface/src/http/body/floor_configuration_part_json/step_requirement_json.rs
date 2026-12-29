use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use serde::Serialize;
use ts_rs::TS;

/// Something a work item must have to be in a step.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "StepRequirement")]
pub enum StepRequirementJson {
    MergeRequest,
    Reviewer,
}

impl From<StepRequirement> for StepRequirementJson {
    fn from(step_requirement: StepRequirement) -> Self {
        match step_requirement {
            StepRequirement::MergeRequest => Self::MergeRequest,
            StepRequirement::Reviewer => Self::Reviewer,
        }
    }
}
