use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::label::Label;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::every_sequence::every_sequence_of_lengths;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_floor_configurations::{
    LineParts, MAIN_LABELS, SmallLine, written_floor_configuration,
};

#[test]
fn the_priority_lists_only_main_labels_of_lines_each_once() {
    let longest_line_count: usize = 3;
    // One longer than the main labels, so that some list repeats one after listing them all.
    let longest_priority_length: usize = MAIN_LABELS.len() + 1;
    let unrestricted_lines: [SmallLine; 3] = MAIN_LABELS.map(|main_label: &str| SmallLine {
        main_label,
        written_line_only: None,
        line_parts: LineParts::StepOnly,
    });
    let main_label_priorities: Vec<Vec<&str>> =
        every_sequence_of_lengths(&MAIN_LABELS, 0, longest_priority_length);
    let small_line_sequences: Vec<Vec<SmallLine>> =
        every_sequence_of_lengths(&unrestricted_lines, 1, longest_line_count);
    check_on_accepted_floor_configurations(
        "the priority lists main labels once",
        small_line_sequences
            .iter()
            .flat_map(|small_lines: &Vec<SmallLine>| {
                main_label_priorities
                    .iter()
                    .map(|main_label_priority: &Vec<&str>| {
                        written_floor_configuration(small_lines, main_label_priority)
                    })
            }),
        |floor_configuration: &FloorConfiguration| {
            assert_lists_main_labels_once(floor_configuration);
            1
        },
    );
}

fn assert_lists_main_labels_once(floor_configuration: &FloorConfiguration) {
    let main_label_priority: &[Label] = &floor_configuration.main_label_priority;
    for listed_label in main_label_priority {
        let times_listed: usize = main_label_priority
            .iter()
            .filter(|other_listed_label: &&Label| *other_listed_label == listed_label)
            .count();
        let line_count: usize = floor_configuration
            .lines
            .iter()
            .filter(|line: &&Line| &line.main_label == listed_label)
            .count();
        assert!(
            times_listed == 1 && line_count > 0,
            "{listed_label} is listed {times_listed} times and is the main label of {line_count} lines\n{}",
            readable_floor_configuration(floor_configuration)
        );
    }
}
