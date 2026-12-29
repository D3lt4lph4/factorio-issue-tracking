use crate::aggregates::floor_configuration::step_requirement::StepRequirement;
use crate::label::Label;

/// One stage of a line, as the owner writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub name: String,
    pub label: Label,
    /// How many work items can be worked on at once.
    pub place_count: u32,
    pub expected_days: f64,
    pub requires: Vec<StepRequirement>,
}
