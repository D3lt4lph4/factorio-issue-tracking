//! Every main label a few lines may be given, missing and blank ones included.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::label::Label;

use crate::every_sequence::every_sequence_of_lengths;
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

const LARGEST_LINE_COUNT: usize = 3;
/// What a line may say of its main label: nothing, a blank in three ways, or a label.
const MAIN_LABELS_OF_LINE: [Option<&str>; 7] = [
    None,
    Some(""),
    Some("  "),
    Some("\t"),
    Some("main::red"),
    Some("main::green"),
    Some("main::blue"),
];

pub fn every_small_main_label_configuration() -> impl Iterator<Item = FloorConfiguration> {
    every_sequence_of_lengths(&MAIN_LABELS_OF_LINE, 1, LARGEST_LINE_COUNT)
        .into_iter()
        .map(|main_labels_of_lines: Vec<Option<&str>>| {
            let lines: Vec<Line> = main_labels_of_lines
                .into_iter()
                .map(|main_label: Option<&str>| Line {
                    main_label: main_label.map(Label::from),
                    ..sound_line("replaced")
                })
                .collect();
            sound_floor_configuration(lines)
        })
}
