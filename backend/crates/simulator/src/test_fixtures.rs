//! Builders for unit tests: a small configuration shaped like the example one (three feeding lines, one development line with a storage), and issues.

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::label::Label;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::starting_world::starting_size::StartingSize;
use crate::rules::starting_world::{WorldStart, starting_world};
use crate::world::World;
use crate::world::create_issue::NewIssue;
use crate::world::issue_position::IssuePosition;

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
    main_label: "cat::functional"
    steps:
      - { name: Drafting,   label: "functional::draft",      place_count: 2, expected_days: 5 }
      - { name: Validation, label: "functional::validation", place_count: 2, expected_days: 3 }
    feeds: development
    exits:
      - { name: Closed without development, label: "functional::no-dev" }
  bugs:
    name: Client bugs
    factory: Main
    main_label: "cat::bug"
    steps:
      - { name: Triage,   label: "bug::triage",   place_count: 2, expected_days: 1 }
      - { name: Analysis, label: "bug::analysis", place_count: 2, expected_days: 2 }
    feeds: development
  technical:
    name: Technical requirements
    factory: Main
    main_label: "cat::technical"
    steps:
      - { name: Drafting, label: "technical::draft", place_count: 2, expected_days: 4 }
    feeds: development
  development:
    name: Development
    factory: Main
    main_label: "cat::dev"
    storage: { name: Backlog, label: "dev::backlog", capacity: 150 }
    steps:
      - { name: Doing,   label: "dev::doing",   place_count: 4, expected_days: 4 }
      - { name: Review,  label: "dev::review",  place_count: 2, expected_days: 2, requires: [merge_request, reviewer] }
      - { name: Test,    label: "dev::test",    place_count: 2, expected_days: 2 }
      - { name: Release, label: "dev::release", place_count: 1, expected_days: 1 }
    ends_at: released
checks:
  - { name: Task identifier, applies_to: all, pattern: "TASK-\\d+" }
"#;

pub const FUNCTIONAL_LINE_INDEX: usize = 0;
pub const BUGS_LINE_INDEX: usize = 1;
pub const TECHNICAL_LINE_INDEX: usize = 2;
pub const DEVELOPMENT_LINE_INDEX: usize = 3;

/// The first step of the functional line.
pub const DRAFTING_ADDRESS: StepAddress = StepAddress {
    line_index: FUNCTIONAL_LINE_INDEX,
    step_index: 0,
};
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

/// The exit "Closed without development", the only one of the functional line.
pub const NO_DEVELOPMENT_EXIT_POSITION: IssuePosition = IssuePosition::InExit {
    line_index: FUNCTIONAL_LINE_INDEX,
    exit_index: 0,
};

/// What the example world is started with.
pub const OPEN_ISSUE_COUNT_PER_FEEDING_LINE: usize = 20;
pub const STORED_ISSUE_COUNT: usize = 300;
pub const CLOSED_ISSUE_COUNT_PER_LINE: usize = 25;
pub const FEATURE_COUNT: usize = 6;
pub const HISTORY_DAYS: i64 = 60;

/// The seed of every test that does not depend on what is drawn.
pub const EXAMPLE_SEED: u64 = 1;
pub const OTHER_SEED: u64 = 2;

pub fn example_layout() -> GitlabLayout {
    layout_from_yaml(FLOOR_CONFIGURATION_YAML)
}

pub fn example_layout_with_label_prefix_features() -> GitlabLayout {
    layout_from_yaml(&FLOOR_CONFIGURATION_YAML.replace(
        "source: epic",
        "source: label_prefix\n  label_prefix: \"feature::\"",
    ))
}

pub fn example_layout_with_functional_storage() -> GitlabLayout {
    layout_from_yaml(&FLOOR_CONFIGURATION_YAML.replace(
        "name: Functional requirements",
        "name: Functional requirements\n    storage: { name: Backlog, label: \"functional::backlog\" }",
    ))
}

fn layout_from_yaml(floor_configuration_yaml: &str) -> GitlabLayout {
    GitlabLayout::new(
        &factory_floor_configuration_document::yaml_document::parse_floor_configuration(
            floor_configuration_yaml,
        )
        .unwrap(),
    )
    .unwrap()
}

pub fn example_floor_configuration() -> FloorConfiguration {
    factory_floor_configuration_document::yaml_document::parse_floor_configuration(
        FLOOR_CONFIGURATION_YAML,
    )
    .unwrap()
}

pub fn example_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap()
}

pub fn example_world_start() -> WorldStart {
    WorldStart {
        starting_size: StartingSize {
            open_issue_count_per_feeding_line: OPEN_ISSUE_COUNT_PER_FEEDING_LINE as u32,
            stored_issue_count: STORED_ISSUE_COUNT as u32,
            closed_issue_count_per_line: CLOSED_ISSUE_COUNT_PER_LINE as u32,
            feature_count: FEATURE_COUNT as u32,
            history_days: HISTORY_DAYS as u32,
        },
        seed: EXAMPLE_SEED,
        started_at: example_now(),
    }
}

pub fn example_world(gitlab_layout: &GitlabLayout) -> World {
    starting_world(gitlab_layout, &example_world_start())
}

/// A world without any issue yet.
pub fn empty_world() -> World {
    World::new(EXAMPLE_SEED)
}

/// An issue to add to a world: `example_issue().labelled(&["cat::dev", "dev::doing"]).add_to(&mut world)`.
pub struct ExampleIssue {
    created_at: DateTime<Utc>,
    project_path: String,
    labels: Vec<Label>,
}

/// For a test where it does not matter when the issue was created.
pub fn example_issue() -> ExampleIssue {
    issue_created_at(example_now())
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
