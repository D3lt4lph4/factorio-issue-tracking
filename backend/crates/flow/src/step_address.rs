//! The address of one step in the factory (line index, step index in file order) and its lookups.

use factory_domain::factory::Factory;
use factory_domain::line::Line;
use factory_domain::step::Step;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepAddress {
    pub line_index: usize,
    pub step_index: usize,
}

impl StepAddress {
    pub fn line_in<'a>(&self, factory: &'a Factory) -> &'a Line {
        &factory.lines[self.line_index]
    }

    pub fn step_in<'a>(&self, factory: &'a Factory) -> &'a Step {
        &factory.lines[self.line_index].steps[self.step_index]
    }

    /// Every step of the factory, line by line, in file order.
    pub fn all(factory: &Factory) -> impl Iterator<Item = StepAddress> + '_ {
        factory
            .lines
            .iter()
            .enumerate()
            .flat_map(|(line_index, line)| {
                (0..line.steps.len()).map(move |step_index| StepAddress {
                    line_index,
                    step_index,
                })
            })
    }
}
