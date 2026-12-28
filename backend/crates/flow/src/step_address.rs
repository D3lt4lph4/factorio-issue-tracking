//! The address of one step on the floor (line index, step index in file order) and its lookups.

use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::step_plan::Step;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepAddress {
    pub line_index: usize,
    pub step_index: usize,
}

impl StepAddress {
    pub fn line_in<'a>(&self, floor_configuration: &'a FloorConfiguration) -> &'a Line {
        &floor_configuration.lines[self.line_index]
    }

    pub fn step_in<'a>(&self, floor_configuration: &'a FloorConfiguration) -> &'a Step {
        &floor_configuration.lines[self.line_index].steps[self.step_index]
    }

    /// Every step of the floor, line by line, in file order.
    pub fn all(floor_configuration: &FloorConfiguration) -> impl Iterator<Item = StepAddress> + '_ {
        floor_configuration.lines.iter().enumerate().flat_map(
            |(line_index, line): (usize, &Line)| {
                (0..line.steps.len()).map(move |step_index: usize| StepAddress {
                    line_index,
                    step_index,
                })
            },
        )
    }
}
