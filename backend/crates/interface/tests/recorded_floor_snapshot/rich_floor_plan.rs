//! A configuration using everything a floor can have: several factories, a line feeding another, storages, exits, parked tanks, a priority between main
//! labels, clients, lines restricted to some work items, a line shipping by train, checks and ore.

use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::check_scope::CheckScope;
use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::factory_plan::FactoryPlan;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;
use factory_domain::computed::floor_plan::zone::Zone;
use factory_domain::label::Label;

use crate::work_item_with_history::now;

/// An open epic with work items everywhere on the floor.
pub const BILLING_ID: i64 = 1;
/// A feature whose source tells no state.
pub const PORTAL_ID: i64 = 2;
/// An epic closed in GitLab: it has no card, and its work items do not name it.
pub const CLOSED_EPIC_ID: i64 = 3;
/// An open epic without any work item.
pub const EMPTY_EPIC_ID: i64 = 4;

/// Flows right; holds every line that does not ship by train, and the ore.
const MAIN_FACTORY_NAME: &str = "Main";
/// Flows up.
const EMAIL_FACTORY_NAME: &str = "By e-mail";
/// Flows down.
const CLIENTS_FACTORY_NAME: &str = "From clients";

pub fn rich_floor_plan() -> FloorPlan {
    FloorPlan {
        gitlab: GitlabScope {
            // `acme/product/mobile` lies inside `acme/product`: the deepest group names the ore patch.
            groups: vec![
                "acme/product".to_string(),
                "acme/product/mobile".to_string(),
                "acme/clients".to_string(),
            ],
            projects: vec!["tools/scripts".to_string()],
        },
        feature_source: FeatureSourcePlan::Epic,
        factories: vec![
            factory_in_zone(MAIN_FACTORY_NAME, "A1", FactoryFlow::Right),
            factory_in_zone(EMAIL_FACTORY_NAME, "B1", FactoryFlow::Up),
            factory_in_zone(CLIENTS_FACTORY_NAME, "B2", FactoryFlow::Down),
        ],
        lines: vec![
            specification_line(),
            development_line(),
            haropa_email_line(),
            haropa_line(),
            support_line(),
            bugs_line(),
            operations_line(),
        ],
        main_label_priority: ["cat::dev", "cat::spec", "cat::support", "kind::bug"]
            .map(Label::from)
            .to_vec(),
        checks: vec![
            Check {
                name: "Task identifier".to_string(),
                applies_to: CheckScope::EveryLine,
                pattern: r"TASK-\d+".to_string(),
            },
            Check {
                name: "Repository named".to_string(),
                applies_to: CheckScope::OneLine {
                    line_key: "development".to_string(),
                },
                pattern: "api|web".to_string(),
            },
        ],
        clients: vec![
            Client {
                key: "haropa".to_string(),
                name: "Haropa".to_string(),
                label: Some(Label::from("Haropa")),
                projects: vec!["acme/clients/haropa".to_string()],
            },
            Client {
                key: "rouen".to_string(),
                name: "Rouen".to_string(),
                label: None,
                projects: vec!["acme/clients/rouen".to_string()],
            },
        ],
        ore_factory_name: Some(MAIN_FACTORY_NAME.to_string()),
    }
}

/// `zone_name` as the configuration file writes it, for example `B2`.
fn factory_in_zone(factory_name: &str, zone_name: &str, factory_flow: FactoryFlow) -> FactoryPlan {
    FactoryPlan {
        name: factory_name.to_string(),
        zone: Zone::from_name(zone_name).unwrap(),
        flows: factory_flow,
    }
}

pub fn rich_features() -> Vec<Feature> {
    let feature: fn(i64, &str, Option<FeatureState>) -> Feature =
        |id: i64, title: &str, feature_state: Option<FeatureState>| Feature {
            id,
            source_ref: format!("source-{id}"),
            title: title.to_string(),
            web_url: feature_state
                .map(|_: FeatureState| format!("https://gitlab.example/epics/{id}")),
            state: feature_state,
            synced_at: now(),
        };
    vec![
        feature(PORTAL_ID, "Client portal", None),
        feature(BILLING_ID, "Billing", Some(FeatureState::Opened)),
        feature(CLOSED_EPIC_ID, "Old connector", Some(FeatureState::Closed)),
        feature(EMPTY_EPIC_ID, "Not split yet", Some(FeatureState::Opened)),
    ]
}

/// Feeds the development line, whose first station is a bottleneck: its own station is blocked.
fn specification_line() -> LinePlan {
    LinePlan {
        main_label: Label::from("cat::spec"),
        exits: vec![ExitPlan {
            name: "Closed without development".to_string(),
            label: Label::from("spec::no-dev"),
        }],
        destination: LineDestination::Feeds {
            line_key: "development".to_string(),
        },
        ..line_with_steps("specification", vec![step("spec::draft")])
    }
}

fn development_line() -> LinePlan {
    LinePlan {
        main_label: Label::from("cat::dev"),
        storage: Some(StoragePlan {
            name: "Backlog".to_string(),
            label: Label::from("dev::backlog"),
            capacity: Some(3),
            priority_prefix: "priority::".to_string(),
        }),
        exits: vec![
            ExitPlan {
                name: "Dropped".to_string(),
                label: Label::from("dev::dropped"),
            },
            ExitPlan {
                name: "Duplicate".to_string(),
                label: Label::from("dev::duplicate"),
            },
        ],
        parked_tanks: vec![
            ParkedTankPlan {
                name: "On hold".to_string(),
                label: Label::from("dev::on-hold"),
            },
            ParkedTankPlan {
                name: "Waiting for the client".to_string(),
                label: Label::from("waiting::client"),
            },
        ],
        ..line_with_steps(
            "development",
            vec![
                step("dev::doing"),
                StepPlan {
                    place_count: 3,
                    requires: vec![StepRequirement::MergeRequest, StepRequirement::Reviewer],
                    ..step("dev::review")
                },
                step("dev::test"),
                StepPlan {
                    expected_days: 0.5,
                    ..step("dev::release")
                },
            ],
        )
    }
}

/// The first of three lines of the main label `cat::support`: only the e-mails of one client.
fn haropa_email_line() -> LinePlan {
    LinePlan {
        key: "haropa_email".to_string(),
        name: "Haropa by e-mail".to_string(),
        factory_name: EMAIL_FACTORY_NAME.to_string(),
        only: Some(LineOnly {
            client: Some("haropa".to_string()),
            by_email: Some(true),
        }),
        ..support_line()
    }
}

/// The second: what is not an e-mail of the same client.
fn haropa_line() -> LinePlan {
    LinePlan {
        key: "haropa".to_string(),
        name: "Haropa".to_string(),
        only: Some(LineOnly {
            client: Some("haropa".to_string()),
            by_email: Some(false),
        }),
        ..support_line()
    }
}

/// The last: takes every support request the first two leave.
fn support_line() -> LinePlan {
    LinePlan {
        main_label: Label::from("cat::support"),
        storage: Some(StoragePlan {
            name: "Inbox".to_string(),
            label: Label::from("support::inbox"),
            capacity: Some(10),
            priority_prefix: "urgency::".to_string(),
        }),
        parked_tanks: vec![ParkedTankPlan {
            name: "Stale".to_string(),
            label: Label::from("support::stale"),
        }],
        factory_name: CLIENTS_FACTORY_NAME.to_string(),
        ships_by: Shipping::Train,
        group: Some("From clients".to_string()),
        ..line_with_steps(
            "support",
            vec![step("support::analysis"), step("support::answer")],
        )
    }
}

/// Its main label is the last of the priority: a bug that is also of another line is on that line.
fn bugs_line() -> LinePlan {
    LinePlan {
        main_label: Label::from("kind::bug"),
        ..line_with_steps("bugs", vec![step("bug::triage")])
    }
}

/// Its main label is not in the priority.
fn operations_line() -> LinePlan {
    LinePlan {
        storage: Some(StoragePlan {
            name: "Planned".to_string(),
            label: Label::from("ops::planned"),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        }),
        ..line_with_steps("operations", vec![step("ops::doing")])
    }
}

/// A line of the main factory that ends, with nothing optional. Its main label is `cat::` and its key.
fn line_with_steps(key: &str, steps: Vec<StepPlan>) -> LinePlan {
    LinePlan {
        key: key.to_string(),
        name: format!("The {key} line"),
        factory_name: MAIN_FACTORY_NAME.to_string(),
        steps,
        exits: vec![],
        storage: None,
        main_label: Label::from(format!("cat::{key}")),
        only: None,
        ships_by: Shipping::Rocket,
        group: None,
        parked_tanks: vec![],
        destination: LineDestination::EndsAt {
            final_state: "released".to_string(),
        },
    }
}

/// A step with one place and two expected days that requires nothing.
fn step(label: &str) -> StepPlan {
    StepPlan {
        name: format!("Step {label}"),
        label: Label::from(label),
        place_count: 1,
        expected_days: 2.0,
        requires: vec![],
    }
}
