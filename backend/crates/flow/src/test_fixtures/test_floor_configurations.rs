use factory_domain::factory::Factory;
use factory_domain::factory_flow::FactoryFlow;
use factory_domain::feature_source::FeatureSource;
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::line::Line;
use factory_domain::step::StepRequirement;
use factory_domain::zone::Zone;

use crate::test_fixtures::{ClientBuilder, LineBuilder, StepBuilder, client, line, step};

/// These lines in the factory `Main`, without checks, clients nor ore.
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
        checks: vec![],
        ore_factory_name: None,
        clients: vec![],
    }
}

pub trait FloorConfigurationBuilder {
    /// Replaces the line of that key by what `changed_line` makes of it.
    fn changing_line(self, line_key: &str, changed_line: fn(Line) -> Line) -> Self;
}

impl FloorConfigurationBuilder for FloorConfiguration {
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

/// Lines without a category: `spec` (step `spec::draft`, exit `spec::no-dev`) feeds `dev` (storage `dev::backlog` of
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

/// `spec` (category `cat::spec`) feeds `dev` (category `cat::dev`, storage `dev::backlog`); `ops` has no category. The
/// ore is shown.
pub fn floor_configuration_with_categories() -> FloorConfiguration {
    FloorConfiguration {
        ore_factory_name: Some("Main".to_string()),
        ..floor_configuration(vec![
            line("spec")
                .in_category("cat::spec")
                .with_step(step("spec::draft").expecting_days(2.0))
                .feeding("dev"),
            line("dev")
                .in_category("cat::dev")
                .with_storage("dev::backlog")
                .with_step(step("dev::doing").expecting_days(2.0)),
            line("ops").with_step(step("ops::doing").expecting_days(2.0)),
        ])
    }
}

/// `floor_configuration_with_categories`, whose line `dev` parks `dev::stale`, then `waiting::client`.
pub fn floor_configuration_with_parked_tanks() -> FloorConfiguration {
    floor_configuration_with_categories().changing_line("dev", |line: Line| {
        line.with_parked_tank("dev::stale")
            .with_parked_tank("waiting::client")
    })
}

/// Three lines where the category decides: `bugs` (category `kind::bug`, only for work items of no other category,
/// storage `bug::new`, step `bug::analyze`), `dev` (category `cat::dev`, storage `dev::backlog`, steps `dev::doing`
/// and `dev::go-prod`), `support` (category `cat::support`, steps `support::doing` and `dev::go-prod`).
pub fn bugs_dev_and_support_floor_configuration() -> FloorConfiguration {
    floor_configuration(vec![
        line("bugs")
            .in_category("kind::bug")
            .only_without_other_category()
            .with_storage("bug::new")
            .with_step(step("bug::analyze"))
            .feeding("dev"),
        line("dev")
            .in_category("cat::dev")
            .with_storage("dev::backlog")
            .with_step(step("dev::doing"))
            .with_step(step("dev::go-prod")),
        line("support")
            .in_category("cat::support")
            .with_step(step("support::doing"))
            .with_step(step("dev::go-prod")),
    ])
}

/// Three support belts sharing the category `cat::support`, the storage `support::new` and the step `support::doing`:
/// `haropa-email` (the client Haropa, created by e-mail), `haropa` (the client Haropa), `support` (everything else).
/// Haropa is told by the label `Haropa` or by the projects under `acme/clients/haropa`.
pub fn support_belts_floor_configuration() -> FloorConfiguration {
    let belt: fn(&str) -> Line = |key: &str| {
        line(key)
            .in_category("cat::support")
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
            belt("haropa").only_for_client("haropa"),
            belt("support"),
        ])
    }
}
