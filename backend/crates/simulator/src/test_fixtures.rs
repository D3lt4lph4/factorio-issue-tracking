//! Builders for unit tests: a small configuration shaped like the example one (three feeding lines, one development line with a storage), and issues.

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label::Label;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::starting_world::starting_size::StartingSize;
use crate::rules::starting_world::{WorldStart, starting_world};
use crate::world::World;
use crate::world::create_issue::NewIssue;

const FLOOR_CONFIGURATION_YAML: &str = r#"
gitlab:
  groups: ["example-group"]
features:
  source: epic
factories:
  - { name: Main, zone: A1 }
lines:
  functional:
    name: Functional requirements
    factory: Main
    steps:
      - { name: Drafting,   label: "functional::draft",      places: 2, expected_days: 5 }
      - { name: Validation, label: "functional::validation", places: 2, expected_days: 3 }
    feeds: development
    exits:
      - { name: Closed without development, label: "functional::no-dev" }
  bugs:
    name: Client bugs
    factory: Main
    steps:
      - { name: Triage,   label: "bug::triage",   places: 2, expected_days: 1 }
      - { name: Analysis, label: "bug::analysis", places: 2, expected_days: 2 }
    feeds: development
  technical:
    name: Technical requirements
    factory: Main
    steps:
      - { name: Drafting, label: "technical::draft", places: 2, expected_days: 4 }
    feeds: development
  development:
    name: Development
    factory: Main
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

pub const FUNCTIONAL_LINE_INDEX: usize = 0;
pub const BUGS_LINE_INDEX: usize = 1;
pub const TECHNICAL_LINE_INDEX: usize = 2;
pub const DEVELOPMENT_LINE_INDEX: usize = 3;

pub const DOING_ADDRESS: StepAddress = development_step_address(0);
pub const REVIEW_ADDRESS: StepAddress = development_step_address(1);
pub const TEST_ADDRESS: StepAddress = development_step_address(2);
pub const RELEASE_ADDRESS: StepAddress = development_step_address(3);

const fn development_step_address(step_index: usize) -> StepAddress {
    StepAddress {
        line_index: DEVELOPMENT_LINE_INDEX,
        step_index,
    }
}

pub fn example_layout() -> GitlabLayout {
    layout_from_yaml(FLOOR_CONFIGURATION_YAML)
}

pub fn example_layout_with_label_prefix_features() -> GitlabLayout {
    layout_from_yaml(&FLOOR_CONFIGURATION_YAML.replace(
        "source: epic",
        "source: label_prefix\n  prefix: \"feature::\"",
    ))
}

pub fn example_layout_with_functional_storage() -> GitlabLayout {
    layout_from_yaml(&FLOOR_CONFIGURATION_YAML.replace(
        "name: Functional requirements",
        "name: Functional requirements\n    storage: { name: Backlog, label: \"functional::backlog\" }",
    ))
}

fn layout_from_yaml(floor_configuration_yaml: &str) -> GitlabLayout {
    GitlabLayout::new(&factory_config::parse_floor_configuration(floor_configuration_yaml).unwrap())
        .unwrap()
}

pub fn example_floor_configuration() -> FloorConfiguration {
    factory_config::parse_floor_configuration(FLOOR_CONFIGURATION_YAML).unwrap()
}

pub fn example_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap()
}

pub fn example_world_start() -> WorldStart {
    WorldStart {
        starting_size: StartingSize::default(),
        seed: 1,
        started_at: example_now(),
    }
}

pub fn example_world(gitlab_layout: &GitlabLayout) -> World {
    starting_world(gitlab_layout, &example_world_start())
}

/// An issue to add to a world: `issue_created_at(example_now()).labelled(&["dev::doing"]).add_to(&mut world)`.
pub struct ExampleIssue {
    created_at: DateTime<Utc>,
    project_path: String,
    labels: Vec<Label>,
}

pub fn issue_created_at(created_at: DateTime<Utc>) -> ExampleIssue {
    ExampleIssue {
        created_at,
        project_path: "example-group/development".to_string(),
        labels: Vec::new(),
    }
}

impl ExampleIssue {
    pub fn in_project(mut self, project_path: &str) -> Self {
        self.project_path = project_path.to_string();
        self
    }

    /// Adds labels, all received when the issue is created.
    pub fn labelled(mut self, labels: &[&str]) -> Self {
        self.labels.extend(labels.iter().copied().map(Label::from));
        self
    }

    /// Returns the id of the issue.
    pub fn add_to(self, world: &mut World) -> i64 {
        let issue_id: i64 = world.create_issue(NewIssue {
            project_path: self.project_path,
            title: "An example".to_string(),
            assignees: Vec::new(),
            feature_index: None,
            created_at: self.created_at,
        });
        for label in &self.labels {
            world.add_label(issue_id, label, self.created_at);
        }
        issue_id
    }
}
