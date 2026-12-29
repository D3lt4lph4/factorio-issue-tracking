//! Every way the ore is left out or lies in a factory, listed or not, with every choice of listed factories.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::factory::Factory;
use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::line::Line;

use crate::every_sequence::every_subset;
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

/// Each factory that may be listed, with the zone it stands in and the way its lines run.
const FACTORIES: [(&str, &str, FactoryFlow); 3] = [
    ("Main", "A1", FactoryFlow::Right),
    ("Annex", "B1", FactoryFlow::Right),
    ("Yard", "C1", FactoryFlow::Down),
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

pub fn every_small_ore_configuration() -> impl Iterator<Item = FloorConfiguration> {
    every_subset(&FACTORIES).into_iter().flat_map(
        |listed_factories: Vec<(&str, &str, FactoryFlow)>| {
            ORE_FACTORY_NAMES.map(|ore_factory_name: Option<&str>| {
                floor_configuration(&listed_factories, ore_factory_name)
            })
        },
    )
}

/// One line stands in each factory, since one without a line is refused wherever the ore lies.
fn floor_configuration(
    listed_factories: &[(&str, &str, FactoryFlow)],
    ore_factory_name: Option<&str>,
) -> FloorConfiguration {
    let lines: Vec<Line> = listed_factories
        .iter()
        .map(|(factory_name, _, _): &(&str, &str, FactoryFlow)| Line {
            factory_name: Some(factory_name.to_string()),
            ..sound_line(&format!("main::{factory_name}"))
        })
        .collect();
    FloorConfiguration {
        factories: listed_factories
            .iter()
            .map(
                |(factory_name, zone_name, factory_flow): &(&str, &str, FactoryFlow)| Factory {
                    name: factory_name.to_string(),
                    zone: zone_name.to_string(),
                    flows: Some(*factory_flow),
                },
            )
            .collect(),
        ore_factory_name: ore_factory_name.map(str::to_string),
        ..sound_floor_configuration(lines)
    }
}
