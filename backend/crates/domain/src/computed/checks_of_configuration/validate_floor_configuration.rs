use crate::aggregates::floor_configuration::check::Check;
use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::floor_plan::factory_plan::Factory;
use crate::computed::floor_plan::feature_source_plan::FeatureSource;
use crate::computed::floor_plan::line_plan::Line;
use crate::label::Label;
use indexmap::IndexMap;

use crate::aggregates::floor_configuration::written_floor_configuration::{
    WrittenFloorConfiguration, WrittenLine, WrittenOre,
};
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::validate_checks::{
    validate_check_scopes, validate_checks,
};
use crate::computed::checks_of_configuration::validate_clients::{
    validate_clients, validate_line_clients,
};
use crate::computed::checks_of_configuration::validate_drawing_limits::validate_drawing_limits;
use crate::computed::checks_of_configuration::validate_factories::validate_factories;
use crate::computed::checks_of_configuration::validate_feature_source::validate_feature_source;
use crate::computed::checks_of_configuration::validate_feeds::validate_feeds;
use crate::computed::checks_of_configuration::validate_gitlab_scope::validate_gitlab_scope;
use crate::computed::checks_of_configuration::validate_line::validate_line;
use crate::computed::checks_of_configuration::validate_line_factories::validate_line_factories;
use crate::computed::checks_of_configuration::validate_main_label_priority::validate_main_label_priority;
use crate::computed::checks_of_configuration::validate_main_labels::validate_main_labels;
use crate::computed::checks_of_configuration::validate_ore::validate_ore;
use crate::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};

/// Runs every check on a written configuration and makes the floor configuration of it. The faults come in two rounds:
/// first those of each part alone; once every part is sound, those between parts (two lines that could take the same work
/// item, a line feeding one that does not exist), which cannot be told from a part that is itself faulty.
pub fn validate_floor_configuration(
    written_floor_configuration: &WrittenFloorConfiguration,
) -> Validated<FloorConfiguration> {
    let floor_configuration_without_ore: FloorConfiguration =
        validate_each_part(written_floor_configuration)?;
    let ore_factory_name: Option<String> = validate_between_parts(
        &floor_configuration_without_ore,
        written_floor_configuration.written_ore.as_ref(),
    )?;
    Ok(FloorConfiguration {
        ore_factory_name,
        ..floor_configuration_without_ore
    })
}

/// The first round: each part on its own. The ore is left out, since it is checked against the factories.
fn validate_each_part(
    written_floor_configuration: &WrittenFloorConfiguration,
) -> Validated<FloorConfiguration> {
    let gitlab: Validated<GitlabScope> = validate_gitlab_scope(&written_floor_configuration.gitlab);
    let feature_source: Validated<FeatureSource> =
        validate_feature_source(&written_floor_configuration.features);
    let factories: Validated<Vec<Factory>> =
        validate_factories(&written_floor_configuration.written_factories);
    let lines: Validated<Vec<Line>> = validate_lines(&written_floor_configuration.lines);
    let clients: Validated<Vec<Client>> = validate_clients(&written_floor_configuration.clients);
    let checks: Validated<Vec<Check>> = validate_checks(&written_floor_configuration.checks);
    sound_unless(
        [
            faults_of(&gitlab),
            faults_of(&feature_source),
            faults_of(&factories),
            faults_of(&lines),
            faults_of(&clients),
            faults_of(&checks),
        ]
        .concat(),
    )?;
    Ok(FloorConfiguration {
        gitlab: gitlab?,
        feature_source: feature_source?,
        factories: factories?,
        lines: lines?,
        main_label_priority: written_floor_configuration
            .main_label_priority
            .iter()
            .map(|main_label: &String| Label::from(main_label.as_str()))
            .collect(),
        checks: checks?,
        ore_factory_name: None,
        clients: clients?,
    })
}

/// The lines in the order written, each checked on its own.
fn validate_lines(written_lines: &IndexMap<String, WrittenLine>) -> Validated<Vec<Line>> {
    if written_lines.is_empty() {
        let lines_place: ConfigurationPlace = ConfigurationPlace::section("lines");
        return Err(vec![ConfigurationFault::NoLines.at(lines_place)]);
    }
    all_sound(
        written_lines
            .iter()
            .map(|(line_key, written_line): (&String, &WrittenLine)| {
                validate_line(line_key, written_line)
            }),
    )
}

/// The checks that compare parts with each other. Returns the name of the factory the ore lies in, `None` without ore.
fn validate_between_parts(
    floor_configuration: &FloorConfiguration,
    written_ore: Option<&WrittenOre>,
) -> Validated<Option<String>> {
    let FloorConfiguration {
        factories,
        lines,
        main_label_priority,
        checks,
        clients,
        ..
    }: &FloorConfiguration = floor_configuration;
    let ore_factory_name: Validated<Option<String>> = validate_ore(written_ore, factories);
    sound_unless(
        [
            faults_of(&validate_line_clients(lines, clients)),
            faults_of(&validate_main_labels(lines)),
            faults_of(&validate_main_label_priority(main_label_priority, lines)),
            faults_of(&validate_feeds(lines)),
            faults_of(&validate_line_factories(lines, factories)),
            faults_of(&validate_drawing_limits(lines, factories)),
            faults_of(&ore_factory_name),
            faults_of(&validate_check_scopes(checks, lines)),
        ]
        .concat(),
    )?;
    ore_factory_name
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::placed_fault::PlacedFault;

    /// A floor of two factories and two lines, sound in every part.
    const SOUND_DOCUMENT: &str = r#"
gitlab: { groups: [acme] }
features: { source: epic }
factories: [{ name: Main, zone: A1 }, { name: Clients, zone: B1 }]
clients:
  haropa: { name: Haropa, label: Haropa }
ore: { factory: Main }
main_label_priority: ["cat::dev"]
lines:
  development:
    name: Development
    factory: Main
    main_label: "cat::dev"
    steps: [{ name: Doing, label: "dev::doing", place_count: 1, expected_days: 1, requires: [reviewer] }]
    ends_at: released
  support:
    name: Support
    factory: Clients
    main_label: "cat::support"
    only: { client: haropa }
    storage: { name: Backlog, label: "support::backlog", capacity: 3 }
    steps: [{ name: Doing, label: "support::doing", place_count: 1, expected_days: 1 }]
    ends_at: resolved
checks: [{ name: Task, applies_to: development, pattern: "TASK" }]
"#;

    /// The places of the faults of `SOUND_DOCUMENT` once each text is replaced by the one beside it.
    fn places_of_faults(replacements: &[(&str, &str)]) -> Vec<String> {
        let mut text: String = SOUND_DOCUMENT.to_string();
        for (sound_text, faulty_text) in replacements {
            assert!(text.contains(sound_text), "{sound_text}");
            text = text.replacen(sound_text, faulty_text, 1);
        }
        let written_floor_configuration: WrittenFloorConfiguration =
            serde_yaml_ng::from_str(&text).unwrap();
        faults_of(&validate_floor_configuration(&written_floor_configuration))
            .iter()
            .map(|placed_fault: &PlacedFault| placed_fault.configuration_place.to_string())
            .collect()
    }

    #[test]
    fn a_sound_configuration_has_no_fault() {
        assert!(places_of_faults(&[]).is_empty());
    }

    #[test]
    fn the_faults_of_every_part_are_returned_together() {
        assert_eq!(
            places_of_faults(&[
                ("groups: [acme]", "groups: [acme, /acme]"),
                ("source: epic", "source: tarot"),
                ("zone: B1", "zone: 1B"),
                (
                    "place_count: 1, expected_days: 1",
                    "place_count: 0, expected_days: 0"
                ),
                ("capacity: 3", "capacity: 0"),
                (", label: Haropa", ""),
                ("pattern: \"TASK\"", "pattern: \"(\""),
            ]),
            [
                "gitlab.groups[1]",
                "features.source",
                "factories[1].zone",
                "lines.development.steps[0].place_count",
                "lines.development.steps[0].expected_days",
                "lines.support.storage.capacity",
                "clients.haropa",
                "checks[0].pattern",
            ]
        );
    }

    #[test]
    fn the_faults_between_parts_are_returned_together() {
        assert_eq!(
            places_of_faults(&[
                ("client: haropa", "client: rouen"),
                ("priority: [\"cat::dev\"]", "priority: [\"cat::nothing\"]"),
                ("ends_at: resolved", "feeds: nowhere"),
                ("zone: B1 }]", "zone: B1 }, { name: Empty, zone: C1 }]"),
                ("ore: { factory: Main }", "ore: { factory: Elsewhere }"),
                ("applies_to: development", "applies_to: nowhere"),
            ]),
            [
                "lines.support.only.client",
                "main_label_priority[0]",
                "lines.support.feeds",
                "factories[2]",
                "ore.factory",
                "checks[0].applies_to",
            ]
        );
    }

    #[test]
    fn the_faults_between_parts_wait_until_every_part_is_sound() {
        assert_eq!(
            places_of_faults(&[
                ("requires: [reviewer]", "requires: [reviewer, coffee]"),
                ("applies_to: development", "applies_to: nowhere"),
            ]),
            ["lines.development.steps[0].requires[1]"]
        );
    }

    #[test]
    fn a_line_with_neither_ends_at_nor_feeds_is_faulted_at_the_line() {
        assert_eq!(
            places_of_faults(&[("    ends_at: resolved\n", "")]),
            ["lines.support"]
        );
    }

    #[test]
    fn a_line_in_an_unknown_factory_does_not_also_leave_a_factory_without_line() {
        assert_eq!(
            places_of_faults(&[("factory: Clients", "factory: Client")]),
            ["lines.support.factory"]
        );
    }

    #[test]
    fn a_cycle_is_reported_once_at_the_line_that_closes_it() {
        assert_eq!(
            places_of_faults(&[
                (", { name: Clients, zone: B1 }", ""),
                ("factory: Clients", "factory: Main"),
                ("ends_at: released", "feeds: support"),
                ("ends_at: resolved", "feeds: development"),
            ]),
            ["lines.support.feeds"]
        );
    }

    #[test]
    fn a_factory_without_a_line_is_faulted_at_the_factory() {
        assert_eq!(
            places_of_faults(&[("factory: Clients", "factory: Main")]),
            ["factories[1]"]
        );
    }
}
