//! Every way a few lines are restricted, to a listed client, to another or to none, with every choice of listed clients.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::label::Label;

use crate::every_sequence::{every_sequence_of_lengths, every_subset};
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

const LARGEST_LINE_COUNT: usize = 2;
const LISTED_CLIENT_KEYS: [&str; 2] = ["north", "south"];
/// What a restriction may say of the client: nothing, a key that may be listed, or one that never is.
const CLIENT_KEYS_OF_RESTRICTION: [Option<&str>; 5] = [
    None,
    Some("north"),
    Some("south"),
    Some("nowhere"),
    Some(""),
];

pub fn every_small_restriction_configuration() -> impl Iterator<Item = FloorConfiguration> {
    let listed_client_keys: Vec<Vec<&str>> = every_subset(&LISTED_CLIENT_KEYS);
    every_sequence_of_lengths(&every_restriction(), 1, LARGEST_LINE_COUNT)
        .into_iter()
        .flat_map(move |restrictions: Vec<Option<LineOnly>>| {
            listed_client_keys
                .clone()
                .into_iter()
                .map(move |client_keys: Vec<&str>| floor_configuration(&restrictions, &client_keys))
        })
}

/// No restriction, then every one by client and by e-mail, the one that restricts nothing included.
fn every_restriction() -> Vec<Option<LineOnly>> {
    let mut restrictions: Vec<Option<LineOnly>> = vec![None];
    for client_key in CLIENT_KEYS_OF_RESTRICTION {
        for by_email in [None, Some(true), Some(false)] {
            restrictions.push(Some(LineOnly {
                client: client_key.map(str::to_string),
                by_email,
            }));
        }
    }
    restrictions
}

/// Each line has a main label of its own, so that no two restrictions clash.
fn floor_configuration(
    restrictions: &[Option<LineOnly>],
    client_keys: &[&str],
) -> FloorConfiguration {
    let lines: Vec<Line> = restrictions
        .iter()
        .enumerate()
        .map(
            |(line_index, restriction): (usize, &Option<LineOnly>)| Line {
                only: restriction.clone(),
                ..sound_line(&format!("main::{line_index}"))
            },
        )
        .collect();
    FloorConfiguration {
        clients: client_keys
            .iter()
            .map(|client_key: &&str| Client {
                key: client_key.to_string(),
                name: client_key.to_string(),
                label: Some(Label::from(format!("client::{client_key}"))),
                projects: vec![],
            })
            .collect(),
        ..sound_floor_configuration(lines)
    }
}
