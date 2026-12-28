//! Every way a few lines are restricted, to a listed client, to another or to none, with every choice of listed clients.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenClient, WrittenFloorConfiguration, WrittenLine, WrittenLineOnly,
};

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

pub fn every_small_restriction_configuration() -> impl Iterator<Item = WrittenFloorConfiguration> {
    let listed_client_keys: Vec<Vec<&str>> = every_subset(&LISTED_CLIENT_KEYS);
    every_sequence_of_lengths(&every_restriction(), 1, LARGEST_LINE_COUNT)
        .into_iter()
        .flat_map(move |restrictions: Vec<Option<WrittenLineOnly>>| {
            listed_client_keys
                .clone()
                .into_iter()
                .map(move |client_keys: Vec<&str>| {
                    written_floor_configuration(&restrictions, &client_keys)
                })
        })
}

/// No restriction, then every one by client and by e-mail, the one that restricts nothing included.
fn every_restriction() -> Vec<Option<WrittenLineOnly>> {
    let mut restrictions: Vec<Option<WrittenLineOnly>> = vec![None];
    for client_key in CLIENT_KEYS_OF_RESTRICTION {
        for by_email in [None, Some(true), Some(false)] {
            restrictions.push(Some(WrittenLineOnly {
                client: client_key.map(str::to_string),
                by_email,
            }));
        }
    }
    restrictions
}

/// Each line has a main label of its own, so that no two restrictions clash.
fn written_floor_configuration(
    restrictions: &[Option<WrittenLineOnly>],
    client_keys: &[&str],
) -> WrittenFloorConfiguration {
    let written_lines: Vec<WrittenLine> = restrictions
        .iter()
        .enumerate()
        .map(
            |(line_index, restriction): (usize, &Option<WrittenLineOnly>)| WrittenLine {
                only: restriction.clone(),
                ..sound_line(&format!("main::{line_index}"))
            },
        )
        .collect();
    WrittenFloorConfiguration {
        clients: client_keys
            .iter()
            .map(|client_key: &&str| {
                let written_client: WrittenClient = WrittenClient {
                    name: client_key.to_string(),
                    label: Some(format!("client::{client_key}")),
                    projects: vec![],
                };
                (client_key.to_string(), written_client)
            })
            .collect(),
        ..sound_floor_configuration(written_lines)
    }
}
