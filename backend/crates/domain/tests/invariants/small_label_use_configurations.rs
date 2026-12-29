//! Every way one line gives a few labels to its steps, exits, storage and parked tanks, the same label several times
//! included.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::exit::Exit;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::aggregates::floor_configuration::parked_tank::ParkedTank;
use factory_domain::aggregates::floor_configuration::storage::Storage;
use factory_domain::label::Label;

use crate::every_sequence::every_sequence_of_lengths;
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line, step};

const PLACE_LABELS: [&str; 4] = ["place::one", "place::two", "place::three", "place::four"];
/// Two, so that a label may be given twice to parts of the same kind.
const LARGEST_PART_COUNT_OF_A_KIND: usize = 2;

pub fn every_small_label_use_configuration() -> impl Iterator<Item = FloorConfiguration> {
    every_line_with_steps()
        .into_iter()
        .flat_map(with_every_choice_of_exits)
        .flat_map(with_every_choice_of_storage)
        .flat_map(with_every_choice_of_parked_tanks)
        .map(|line: Line| sound_floor_configuration(vec![line]))
}

/// A line has at least one step.
fn every_line_with_steps() -> Vec<Line> {
    every_sequence_of_lengths(&PLACE_LABELS, 1, LARGEST_PART_COUNT_OF_A_KIND)
        .into_iter()
        .map(|step_labels: Vec<&str>| Line {
            steps: step_labels.into_iter().map(step).collect(),
            ..sound_line("main::red")
        })
        .collect()
}

fn with_every_choice_of_exits(line: Line) -> Vec<Line> {
    every_sequence_of_lengths(&PLACE_LABELS, 0, LARGEST_PART_COUNT_OF_A_KIND)
        .into_iter()
        .map(|exit_labels: Vec<&str>| Line {
            exits: exit_labels
                .into_iter()
                .map(|exit_label: &str| Exit {
                    name: "Exit".to_string(),
                    label: Label::from(exit_label),
                })
                .collect(),
            ..line.clone()
        })
        .collect()
}

/// A line has one storage at most.
fn with_every_choice_of_storage(line: Line) -> Vec<Line> {
    every_sequence_of_lengths(&PLACE_LABELS, 0, 1)
        .into_iter()
        .map(|storage_labels: Vec<&str>| Line {
            storage: storage_labels.first().map(|storage_label: &&str| Storage {
                name: "Storage".to_string(),
                label: Label::from(*storage_label),
                capacity: None,
                priority_prefix: None,
            }),
            ..line.clone()
        })
        .collect()
}

fn with_every_choice_of_parked_tanks(line: Line) -> Vec<Line> {
    every_sequence_of_lengths(&PLACE_LABELS, 0, LARGEST_PART_COUNT_OF_A_KIND)
        .into_iter()
        .map(|parked_tank_labels: Vec<&str>| Line {
            parked_tanks: parked_tank_labels
                .into_iter()
                .map(|parked_tank_label: &str| ParkedTank {
                    name: "Parked".to_string(),
                    label: Label::from(parked_tank_label),
                })
                .collect(),
            ..line.clone()
        })
        .collect()
}
