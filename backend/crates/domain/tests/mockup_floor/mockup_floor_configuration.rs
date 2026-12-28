//! The floor configuration of the mock-up, with its places and expected days.

use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::factory_plan::FactoryPlan;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::zone::Zone;
use factory_domain::label::Label;

/// The four lines of the mock-up.
pub fn mockup_floor_configuration() -> FloorPlan {
    FloorPlan {
        gitlab: GitlabScope::default(),
        feature_source: FeatureSourcePlan::Epic,
        factories: vec![FactoryPlan {
            name: "Main".to_string(),
            zone: Zone {
                column_number: 1,
                row_number: 1,
            },
            flows: FactoryFlow::Right,
        }],
        lines: vec![
            functional_line(),
            technical_line(),
            bugs_line(),
            development_line(),
        ],
        main_label_priority: vec![],
        checks: vec![],
        ore_factory_name: None,
        clients: vec![],
    }
}

fn functional_line() -> LinePlan {
    LinePlan {
        name: "Functional requirements".to_string(),
        steps: vec![
            StepPlan {
                name: "Drafting".to_string(),
                place_count: 2,
                expected_days: 5.0,
                ..step("functional::draft")
            },
            StepPlan {
                name: "Validation".to_string(),
                place_count: 2,
                expected_days: 3.0,
                ..step("functional::validation")
            },
        ],
        exits: vec![ExitPlan {
            name: "Closed without development".to_string(),
            label: Label::from("functional::no-dev"),
        }],
        ..line_feeding_development("functional")
    }
}

fn technical_line() -> LinePlan {
    LinePlan {
        name: "Technical requirements".to_string(),
        steps: vec![
            StepPlan {
                name: "Drafting".to_string(),
                place_count: 2,
                expected_days: 5.0,
                ..step("technical::draft")
            },
            StepPlan {
                name: "Validation".to_string(),
                place_count: 1,
                expected_days: 3.0,
                ..step("technical::validation")
            },
        ],
        ..line_feeding_development("technical")
    }
}

fn bugs_line() -> LinePlan {
    LinePlan {
        name: "Client bugs".to_string(),
        steps: vec![
            StepPlan {
                name: "Qualifying".to_string(),
                place_count: 2,
                expected_days: 2.0,
                ..step("support::qualifying")
            },
            StepPlan {
                name: "Reproducing".to_string(),
                place_count: 2,
                expected_days: 2.0,
                ..step("support::reproducing")
            },
        ],
        ..line_feeding_development("bugs")
    }
}

fn development_line() -> LinePlan {
    LinePlan {
        name: "Development".to_string(),
        steps: vec![
            StepPlan {
                name: "Doing".to_string(),
                place_count: 4,
                expected_days: 4.0,
                ..step("dev::doing")
            },
            StepPlan {
                name: "Review".to_string(),
                place_count: 2,
                expected_days: 2.0,
                requires: vec![StepRequirement::MergeRequest, StepRequirement::Reviewer],
                ..step("dev::review")
            },
            StepPlan {
                name: "Test".to_string(),
                place_count: 2,
                expected_days: 3.0,
                ..step("dev::test")
            },
            StepPlan {
                name: "Release".to_string(),
                place_count: 2,
                expected_days: 2.0,
                ..step("dev::to-release")
            },
        ],
        destination: LineDestination::EndsAt {
            final_state: "released".to_string(),
        },
        ..line_feeding_development("development")
    }
}

/// A step of one place, that expects one day and requires nothing, with no name yet.
fn step(label: &str) -> StepPlan {
    StepPlan {
        name: String::new(),
        label: Label::from(label),
        place_count: 1,
        expected_days: 1.0,
        requires: vec![],
    }
}

/// A line of the factory `Main` without a name nor a step yet, that feeds the line `development`. Its main label is
/// `cat::` and its key.
fn line_feeding_development(key: &str) -> LinePlan {
    LinePlan {
        key: key.to_string(),
        name: String::new(),
        factory_name: "Main".to_string(),
        steps: vec![],
        exits: vec![],
        storage: None,
        main_label: Label::from(format!("cat::{key}")),
        only: None,
        group: None,
        parked_tanks: vec![],
        ships_by: Shipping::Rocket,
        destination: LineDestination::Feeds {
            line_key: "development".to_string(),
        },
    }
}
