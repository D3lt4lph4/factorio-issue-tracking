//! Every way a few checks on work items apply to all lines, to a line that exists or to none, with every choice of lines.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::check_scope::{ALL_LINES, CheckScope};
use factory_domain::aggregates::floor_configuration::line::Line;

use crate::every_sequence::{every_sequence_of_lengths, every_subset};
use crate::sound_floor_configuration::{sound_floor_configuration, sound_line};

const LARGEST_CHECK_COUNT: usize = 2;
/// The last is what a check says to apply to every line.
const LINE_KEYS: [&str; 3] = ["development", "support", "all"];
/// What a check may apply to: all lines, a line that may exist, or one that never does.
const CHECK_SCOPES: [&str; 6] = ["all", "development", "support", "nowhere", "All", ""];

pub fn every_small_check_configuration() -> impl Iterator<Item = FloorConfiguration> {
    let check_scopes: Vec<Vec<&str>> =
        every_sequence_of_lengths(&CHECK_SCOPES, 0, LARGEST_CHECK_COUNT);
    every_subset(&LINE_KEYS)
        .into_iter()
        .flat_map(move |line_keys: Vec<&str>| {
            check_scopes
                .clone()
                .into_iter()
                .map(move |scopes_of_checks: Vec<&str>| {
                    floor_configuration(&line_keys, &scopes_of_checks)
                })
        })
}

fn floor_configuration(line_keys: &[&str], scopes_of_checks: &[&str]) -> FloorConfiguration {
    FloorConfiguration {
        lines: line_keys
            .iter()
            .map(|line_key: &&str| Line {
                key: line_key.to_string(),
                ..sound_line(&format!("main::{line_key}"))
            })
            .collect(),
        checks: scopes_of_checks
            .iter()
            .map(|check_scope: &&str| Check {
                name: "A check".to_string(),
                applies_to: written_check_scope(check_scope),
                pattern: "TASK".to_string(),
            })
            .collect(),
        ..sound_floor_configuration(vec![])
    }
}

/// What a document writing this text under `applies_to` says.
fn written_check_scope(check_scope: &str) -> CheckScope {
    if check_scope == ALL_LINES {
        CheckScope::EveryLine
    } else {
        CheckScope::OneLine {
            line_key: check_scope.to_string(),
        }
    }
}
