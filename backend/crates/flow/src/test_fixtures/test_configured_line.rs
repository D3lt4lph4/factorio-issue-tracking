use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::exit_plan::Exit;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::parked_tank_plan::ParkedTank;
use factory_domain::computed::floor_plan::step_plan::Step;

use crate::step_address::StepAddress;

/// A line of a floor configuration, found by its key, that tells where it and its parts stand in the configuration.
pub struct ConfiguredLine<'a> {
    pub line_index: usize,
    line: &'a Line,
}

pub fn line_in<'a>(
    floor_configuration: &'a FloorConfiguration,
    line_key: &str,
) -> ConfiguredLine<'a> {
    let line_index: usize = floor_configuration
        .lines
        .iter()
        .position(|line: &Line| line.key == line_key)
        .unwrap();
    ConfiguredLine {
        line_index,
        line: &floor_configuration.lines[line_index],
    }
}

impl ConfiguredLine<'_> {
    pub fn step_address(&self, step_label: &str) -> StepAddress {
        let step_index: usize = self
            .line
            .steps
            .iter()
            .position(|step: &Step| step.label.as_str() == step_label)
            .unwrap();
        StepAddress {
            line_index: self.line_index,
            step_index,
        }
    }

    pub fn exit_index(&self, exit_label: &str) -> usize {
        self.line
            .exits
            .iter()
            .position(|exit: &Exit| exit.label.as_str() == exit_label)
            .unwrap()
    }

    pub fn parked_tank_index(&self, parked_label: &str) -> usize {
        self.line
            .parked_tanks
            .iter()
            .position(|parked_tank: &ParkedTank| parked_tank.label.as_str() == parked_label)
            .unwrap()
    }
}

/// The key of the line at that index, for a function that tells a line by its index.
pub fn line_key_at(
    floor_configuration: &FloorConfiguration,
    line_index: Option<usize>,
) -> Option<&str> {
    line_index.map(|line_index: usize| floor_configuration.lines[line_index].key.as_str())
}
