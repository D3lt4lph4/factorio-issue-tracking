//! The address of one step in the factory (line index, step index in file order) and its lookups.

use factory_domain::factory::Factory;
use factory_domain::line::Line;
use factory_domain::step::Step;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepAt {
    pub line: usize,
    pub step: usize,
}

impl StepAt {
    pub fn line_in<'a>(&self, factory: &'a Factory) -> &'a Line {
        &factory.lines[self.line]
    }

    pub fn step_in<'a>(&self, factory: &'a Factory) -> &'a Step {
        &factory.lines[self.line].steps[self.step]
    }

    /// Every step of the factory, line by line, in file order.
    pub fn all(factory: &Factory) -> impl Iterator<Item = StepAt> + '_ {
        factory
            .lines
            .iter()
            .enumerate()
            .flat_map(|(line, l)| (0..l.steps.len()).map(move |step| StepAt { line, step }))
    }
}
