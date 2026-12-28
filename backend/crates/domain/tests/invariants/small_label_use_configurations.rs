//! Every way one line gives a few labels to its steps, exits, storage and parked tanks, the same label several times
//! included.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenExit, WrittenFloorConfiguration, WrittenLine, WrittenParkedTank, WrittenStorage,
};

use crate::every_sequence::every_sequence_of_lengths;
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line, written_step};

const PLACE_LABELS: [&str; 4] = ["place::one", "place::two", "place::three", "place::four"];
/// Two, so that a label may be given twice to parts of the same kind.
const LARGEST_PART_COUNT_OF_A_KIND: usize = 2;

pub fn every_small_label_use_configuration() -> impl Iterator<Item = WrittenFloorConfiguration> {
    every_line_with_steps()
        .into_iter()
        .flat_map(with_every_choice_of_exits)
        .flat_map(with_every_choice_of_storage)
        .flat_map(with_every_choice_of_parked_tanks)
        .map(|written_line: WrittenLine| sound_floor_configuration(vec![written_line]))
}

/// A line has at least one step.
fn every_line_with_steps() -> Vec<WrittenLine> {
    every_sequence_of_lengths(&PLACE_LABELS, 1, LARGEST_PART_COUNT_OF_A_KIND)
        .into_iter()
        .map(|step_labels: Vec<&str>| WrittenLine {
            steps: step_labels.into_iter().map(written_step).collect(),
            ..sound_line("main::red")
        })
        .collect()
}

fn with_every_choice_of_exits(written_line: WrittenLine) -> Vec<WrittenLine> {
    every_sequence_of_lengths(&PLACE_LABELS, 0, LARGEST_PART_COUNT_OF_A_KIND)
        .into_iter()
        .map(|exit_labels: Vec<&str>| WrittenLine {
            exits: exit_labels
                .into_iter()
                .map(|exit_label: &str| WrittenExit {
                    name: "Exit".to_string(),
                    label: exit_label.to_string(),
                })
                .collect(),
            ..written_line.clone()
        })
        .collect()
}

/// A line has one storage at most.
fn with_every_choice_of_storage(written_line: WrittenLine) -> Vec<WrittenLine> {
    every_sequence_of_lengths(&PLACE_LABELS, 0, 1)
        .into_iter()
        .map(|storage_labels: Vec<&str>| WrittenLine {
            storage: storage_labels
                .first()
                .map(|storage_label: &&str| WrittenStorage {
                    name: "Storage".to_string(),
                    label: storage_label.to_string(),
                    capacity: None,
                    priority_prefix: None,
                }),
            ..written_line.clone()
        })
        .collect()
}

fn with_every_choice_of_parked_tanks(written_line: WrittenLine) -> Vec<WrittenLine> {
    every_sequence_of_lengths(&PLACE_LABELS, 0, LARGEST_PART_COUNT_OF_A_KIND)
        .into_iter()
        .map(|parked_tank_labels: Vec<&str>| WrittenLine {
            parked_tanks: parked_tank_labels
                .into_iter()
                .map(|parked_tank_label: &str| WrittenParkedTank {
                    name: "Parked".to_string(),
                    label: parked_tank_label.to_string(),
                })
                .collect(),
            ..written_line.clone()
        })
        .collect()
}
