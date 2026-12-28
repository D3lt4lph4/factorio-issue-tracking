//! Every way a few lines name factories, listed or not, with every choice of listed factories.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenFactory, WrittenFloorConfiguration, WrittenLine,
};

use crate::every_sequence::{every_sequence_of_lengths, every_subset};
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

const LARGEST_LINE_COUNT: usize = 3;
/// Each factory that may be listed, with the zone it stands in.
const FACTORY_ZONES: [(&str, &str); 3] = [("Main", "A1"), ("Annex", "B1"), ("Yard", "C1")];
/// What a line may say of its factory: nothing, a name that may be listed, one that never is, or a blank.
const FACTORY_NAMES_OF_LINE: [Option<&str>; 6] = [
    None,
    Some("Main"),
    Some("Annex"),
    Some("Yard"),
    Some("Nowhere"),
    Some(" "),
];

pub fn every_small_line_factory_configuration() -> impl Iterator<Item = WrittenFloorConfiguration> {
    let listed_factories: Vec<Vec<(&str, &str)>> = every_subset(&FACTORY_ZONES);
    every_sequence_of_lengths(&FACTORY_NAMES_OF_LINE, 1, LARGEST_LINE_COUNT)
        .into_iter()
        .flat_map(move |factory_names_of_lines: Vec<Option<&str>>| {
            listed_factories
                .clone()
                .into_iter()
                .map(move |factory_zones: Vec<(&str, &str)>| {
                    written_floor_configuration(&factory_names_of_lines, &factory_zones)
                })
        })
}

fn written_floor_configuration(
    factory_names_of_lines: &[Option<&str>],
    factory_zones: &[(&str, &str)],
) -> WrittenFloorConfiguration {
    let written_lines: Vec<WrittenLine> = factory_names_of_lines
        .iter()
        .enumerate()
        .map(
            |(line_index, factory_name): (usize, &Option<&str>)| WrittenLine {
                factory_name: factory_name.map(str::to_string),
                ..sound_line(&format!("main::{line_index}"))
            },
        )
        .collect();
    WrittenFloorConfiguration {
        written_factories: factory_zones
            .iter()
            .map(|(factory_name, zone_name): &(&str, &str)| WrittenFactory {
                name: factory_name.to_string(),
                zone: zone_name.to_string(),
                flows: None,
            })
            .collect(),
        ..sound_floor_configuration(written_lines)
    }
}
