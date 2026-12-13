//! Builders for unit tests: a small configuration shaped like the example one (two feeding lines, one development line with a storage).

use chrono::{DateTime, TimeZone, Utc};

use crate::rules::starting_world::{StartingSize, starting_world};
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

const FACTORY_YAML: &str = r#"
gitlab:
  groups: ["example-group"]
features:
  source: epic
lines:
  functional:
    name: Functional requirements
    steps:
      - { name: Drafting,   label: "functional::draft",      places: 2, expected_days: 5 }
      - { name: Validation, label: "functional::validation", places: 2, expected_days: 3 }
    feeds: development
    exits:
      - { name: Closed without development, label: "functional::no-dev" }
  bugs:
    name: Client bugs
    steps:
      - { name: Triage,   label: "bug::triage",   places: 2, expected_days: 1 }
      - { name: Analysis, label: "bug::analysis", places: 2, expected_days: 2 }
    feeds: development
  technical:
    name: Technical requirements
    steps:
      - { name: Drafting, label: "technical::draft", places: 2, expected_days: 4 }
    feeds: development
  development:
    name: Development
    storage: { name: Backlog, label: "dev::backlog", capacity: 150 }
    steps:
      - { name: Doing,   label: "dev::doing",   places: 4, expected_days: 4 }
      - { name: Review,  label: "dev::review",  places: 2, expected_days: 2, requires: [merge_request, reviewer] }
      - { name: Test,    label: "dev::test",    places: 2, expected_days: 2 }
      - { name: Release, label: "dev::release", places: 1, expected_days: 1 }
    ends_at: released
checks:
  - { name: Task identifier, applies_to: all, pattern: "TASK-\\d+" }
"#;

/// The index of the development line in the configuration above.
pub const DEVELOPMENT: usize = 3;

pub fn example_setup() -> SimulatedSetup {
    let factory = factory_config::parse_factory(FACTORY_YAML).unwrap();
    SimulatedSetup::new(factory).unwrap()
}

pub fn example_setup_with_label_prefix_features() -> SimulatedSetup {
    let yaml = FACTORY_YAML.replace(
        "source: epic",
        "source: label_prefix\n  prefix: \"feature::\"",
    );
    SimulatedSetup::new(factory_config::parse_factory(&yaml).unwrap()).unwrap()
}

pub fn example_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap()
}

pub fn example_world(setup: &SimulatedSetup) -> World {
    starting_world(setup, &StartingSize::default(), 1, example_now())
}
