//! The address of one step on the floor (line index, step index in file order) and its lookups.

use crate::computed::floor_plan::FloorPlan;
use crate::computed::floor_plan::line_plan::LinePlan;
use crate::computed::floor_plan::step_plan::StepPlan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepAddress {
    pub line_index: usize,
    pub step_index: usize,
}

impl StepAddress {
    pub fn line_in<'a>(&self, floor_configuration: &'a FloorPlan) -> &'a LinePlan {
        &floor_configuration.lines[self.line_index]
    }

    pub fn step_in<'a>(&self, floor_configuration: &'a FloorPlan) -> &'a StepPlan {
        &floor_configuration.lines[self.line_index].steps[self.step_index]
    }

    /// Every step of the floor, line by line, in file order.
    pub fn all(floor_configuration: &FloorPlan) -> impl Iterator<Item = StepAddress> + '_ {
        floor_configuration.lines.iter().enumerate().flat_map(
            |(line_index, line): (usize, &LinePlan)| {
                (0..line.steps.len()).map(move |step_index: usize| StepAddress {
                    line_index,
                    step_index,
                })
            },
        )
    }
}
