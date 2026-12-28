//! Every way the ore is left out or lies in a factory, listed or not, with every choice of listed factories.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenFactory, WrittenFloorConfiguration, WrittenLine, WrittenOre,
};

use crate::every_sequence::every_subset;
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

/// Each factory that may be listed, with the zone it stands in and the way its lines run.
const FACTORIES: [(&str, &str, &str); 3] = [
    ("Main", "A1", "right"),
    ("Annex", "B1", "right"),
    ("Yard", "C1", "down"),
];
/// Where the ore may be said to lie: nowhere, in a factory that may be listed, in one that never is, or in a blank.
const ORE_FACTORY_NAMES: [Option<&str>; 8] = [
    None,
    Some("Main"),
    Some(" Main "),
    Some("main"),
    Some("Annex"),
    Some("Yard"),
    Some("Nowhere"),
    Some(" "),
];

pub fn every_small_ore_configuration() -> impl Iterator<Item = WrittenFloorConfiguration> {
    every_subset(&FACTORIES)
        .into_iter()
        .flat_map(|listed_factories: Vec<(&str, &str, &str)>| {
            ORE_FACTORY_NAMES.map(|ore_factory_name: Option<&str>| {
                written_floor_configuration(&listed_factories, ore_factory_name)
            })
        })
}

/// One line stands in each factory, since one without a line is refused wherever the ore lies.
fn written_floor_configuration(
    listed_factories: &[(&str, &str, &str)],
    ore_factory_name: Option<&str>,
) -> WrittenFloorConfiguration {
    let written_lines: Vec<WrittenLine> = listed_factories
        .iter()
        .map(|(factory_name, _, _): &(&str, &str, &str)| WrittenLine {
            factory_name: Some(factory_name.to_string()),
            ..sound_line(&format!("main::{factory_name}"))
        })
        .collect();
    WrittenFloorConfiguration {
        written_factories: listed_factories
            .iter()
            .map(
                |(factory_name, zone_name, flows): &(&str, &str, &str)| WrittenFactory {
                    name: factory_name.to_string(),
                    zone: zone_name.to_string(),
                    flows: Some(flows.to_string()),
                },
            )
            .collect(),
        written_ore: ore_factory_name.map(|factory_name: &str| WrittenOre {
            factory_name: factory_name.to_string(),
        }),
        ..sound_floor_configuration(written_lines)
    }
}
