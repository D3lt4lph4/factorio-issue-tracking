use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::step_plan::Step;
use factory_domain::label::Label;

/// A step named after its label, with one place and one expected day, that requires nothing.
pub fn step(label: &str) -> Step {
    Step {
        name: label.to_string(),
        label: Label::from(label),
        place_count: 1,
        expected_days: 1.0,
        requires: vec![],
    }
}

pub trait StepBuilder {
    fn expecting_days(self, expected_days: f64) -> Self;
    fn requiring(self, step_requirement: StepRequirement) -> Self;
}

impl StepBuilder for Step {
    fn expecting_days(mut self, expected_days: f64) -> Self {
        self.expected_days = expected_days;
        self
    }

    fn requiring(mut self, step_requirement: StepRequirement) -> Self {
        self.requires.push(step_requirement);
        self
    }
}
