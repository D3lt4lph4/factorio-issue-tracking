//! Every way a few factories, each with a line, are named and placed, sound or not.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::factory::Factory;
use factory_domain::aggregates::floor_configuration::line::Line;

use crate::every_sequence::every_sequence_of_lengths;
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

const LARGEST_FACTORY_COUNT: usize = 3;
/// The first three are one name written in three ways.
const FACTORY_NAMES: [&str; 5] = ["Main", "main", " Main ", "Annex", "Yard"];
/// The first two are one zone written in two ways.
const ZONE_NAMES: [&str; 4] = ["A1", "a1", "B1", "A2"];

pub fn every_small_factory_configuration() -> impl Iterator<Item = FloorConfiguration> {
    every_sequence_of_lengths(&every_small_factory(), 1, LARGEST_FACTORY_COUNT)
        .into_iter()
        .map(floor_configuration)
}

fn every_small_factory() -> Vec<Factory> {
    let mut small_factories: Vec<Factory> = vec![];
    for factory_name in FACTORY_NAMES {
        for zone_name in ZONE_NAMES {
            small_factories.push(Factory {
                name: factory_name.to_string(),
                zone: zone_name.to_string(),
                flows: None,
            });
        }
    }
    small_factories
}

/// A factory without a line is refused, so each has one, which names it as the list does.
fn floor_configuration(factories: Vec<Factory>) -> FloorConfiguration {
    let lines: Vec<Line> = factories
        .iter()
        .enumerate()
        .map(|(factory_index, factory): (usize, &Factory)| Line {
            factory_name: Some(factory.name.clone()),
            ..sound_line(&format!("main::{factory_index}"))
        })
        .collect();
    FloorConfiguration {
        factories,
        ..sound_floor_configuration(lines)
    }
}
