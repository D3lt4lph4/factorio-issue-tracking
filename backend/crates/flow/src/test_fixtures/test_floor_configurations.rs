use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::factory_plan::Factory;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSource;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::zone::Zone;
use factory_domain::label::Label;

use crate::test_fixtures::{ClientBuilder, LineBuilder, StepBuilder, client, line, step};

/// These lines in the factory `Main`, without a priority between their main labels, checks, clients nor ore.
pub fn floor_configuration(lines: Vec<Line>) -> FloorConfiguration {
    FloorConfiguration {
        gitlab: GitlabScope::default(),
        feature_source: FeatureSource::Epic,
        factories: vec![Factory {
            name: "Main".to_string(),
            zone: Zone {
                column_number: 1,
                row_number: 1,
            },
            flows: FactoryFlow::Right,
        }],
        lines,
        main_label_priority: vec![],
        checks: vec![],
        ore_factory_name: None,
        clients: vec![],
    }
}

pub trait FloorConfigurationBuilder {
    /// The first main label wins over the others.
    fn with_main_label_priority(self, main_labels: &[&str]) -> Self;
    /// Replaces the line of that key by what `changed_line` makes of it.
    fn changing_line(self, line_key: &str, changed_line: fn(Line) -> Line) -> Self;
}

impl FloorConfigurationBuilder for FloorConfiguration {
    fn with_main_label_priority(mut self, main_labels: &[&str]) -> Self {
        self.main_label_priority = main_labels.iter().copied().map(Label::from).collect();
        self
    }

    fn changing_line(mut self, line_key: &str, changed_line: fn(Line) -> Line) -> Self {
        self.lines = self
            .lines
            .into_iter()
            .map(|line: Line| {
                if line.key == line_key {
                    changed_line(line)
                } else {
                    line
                }
            })
            .collect();
        self
    }
}

/// `spec` (step `spec::draft`, exit `spec::no-dev`) feeds `dev` (storage `dev::backlog` of
/// capacity 2, steps `dev::doing` and `dev::review`, which requires a merge request and a reviewer); `empty` has no step.
pub fn spec_and_dev_floor_configuration() -> FloorConfiguration {
    floor_configuration(vec![
        line("spec")
            .with_step(step("spec::draft").expecting_days(2.0))
            .with_exit("spec::no-dev")
            .feeding("dev"),
        line("dev")
            .with_storage_of_capacity("dev::backlog", 2)
            .with_step(step("dev::doing").expecting_days(2.0))
            .with_step(
                step("dev::review")
                    .requiring(StepRequirement::MergeRequest)
                    .requiring(StepRequirement::Reviewer),
            ),
        line("empty"),
    ])
}

/// `spec` (step `spec::draft`) feeds `dev` (storage `dev::backlog`, step `dev::doing`); `ops` has the step `ops::doing`.
/// The ore is shown.
pub fn floor_configuration_with_ore() -> FloorConfiguration {
    FloorConfiguration {
        ore_factory_name: Some("Main".to_string()),
        ..floor_configuration(vec![
            line("spec")
                .with_step(step("spec::draft").expecting_days(2.0))
                .feeding("dev"),
            line("dev")
                .with_storage("dev::backlog")
                .with_step(step("dev::doing").expecting_days(2.0)),
            line("ops").with_step(step("ops::doing").expecting_days(2.0)),
        ])
    }
}

/// `floor_configuration_with_ore`, whose line `dev` parks `dev::stale`, then `waiting::client`.
pub fn floor_configuration_with_parked_tanks() -> FloorConfiguration {
    floor_configuration_with_ore().changing_line("dev", |line: Line| {
        line.with_parked_tank("dev::stale")
            .with_parked_tank("waiting::client")
    })
}

/// `bugs` (main label `kind::bug`, storage `bug::new`, step `bug::analyze`), `dev` (storage `dev::backlog`, steps
/// `dev::doing` and `dev::go-prod`), `support` (steps `support::doing` and `dev::go-prod`). `cat::dev` wins over
/// `cat::support`, and both over `kind::bug`.
pub fn bugs_dev_and_support_floor_configuration() -> FloorConfiguration {
    floor_configuration(vec![
        line("bugs")
            .of_main_label("kind::bug")
            .with_storage("bug::new")
            .with_step(step("bug::analyze"))
            .feeding("dev"),
        line("dev")
            .with_storage("dev::backlog")
            .with_step(step("dev::doing"))
            .with_step(step("dev::go-prod")),
        line("support")
            .with_step(step("support::doing"))
            .with_step(step("dev::go-prod")),
    ])
    .with_main_label_priority(&["cat::dev", "cat::support", "kind::bug"])
}

/// Three support belts sharing the main label `cat::support`, the storage `support::new` and the step `support::doing`:
/// `haropa-email` (the client Haropa, created by e-mail), `haropa` (the client Haropa, not created by e-mail), `support`
/// (everything else).
/// Haropa is told by the label `Haropa` or by the projects under `acme/clients/haropa`.
pub fn support_belts_floor_configuration() -> FloorConfiguration {
    let belt: fn(&str) -> Line = |key: &str| {
        line(key)
            .of_main_label("cat::support")
            .with_storage("support::new")
            .with_step(step("support::doing"))
    };
    FloorConfiguration {
        clients: vec![
            client("haropa")
                .told_by_label("Haropa")
                .told_by_project("acme/clients/haropa"),
        ],
        ..floor_configuration(vec![
            belt("haropa-email")
                .only_for_client("haropa")
                .only_for_emails(),
            belt("haropa").only_for_client("haropa").only_for_no_email(),
            belt("support"),
        ])
    }
}
