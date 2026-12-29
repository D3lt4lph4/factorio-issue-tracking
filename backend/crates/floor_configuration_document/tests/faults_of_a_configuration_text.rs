//! Which faults a configuration text is refused for, together and in which order: first the words that are not on their closed
//! list, then the faults of each part alone, then those between parts.

use factory_domain::computed::checks_of_configuration::faults_of_floor_configuration::FaultsOfFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_floor_configuration_document::document_error::DocumentError;
use factory_floor_configuration_document::yaml_document::parse_floor_plan;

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
    let placed_faults: Vec<PlacedFault> = match parse_floor_plan(&text) {
        Ok(_) => vec![],
        Err(DocumentError::Faulty(FaultsOfFloorConfiguration(placed_faults))) => placed_faults,
        Err(DocumentError::Parse(error)) => panic!("the text is not a configuration: {error}"),
    };
    placed_faults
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
            ("source: epic", "source: label_prefix"),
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
            "features.label_prefix",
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
            ("capacity: 3", "capacity: 0"),
            ("applies_to: development", "applies_to: nowhere"),
        ]),
        ["lines.support.storage.capacity"]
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

#[test]
fn an_unknown_word_is_told_before_the_faults_of_the_parts() {
    assert_eq!(
        places_of_faults(&[
            ("zone: B1", "zone: 1B"),
            ("requires: [reviewer]", "requires: [reviewer, coffee]"),
            ("capacity: 3", "capacity: 0"),
        ]),
        ["lines.development.steps[0].requires[1]"]
    );
}
