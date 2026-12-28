//! The floor configuration of the mock-up, with its places and expected days.

use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::exit_plan::Exit;
use factory_domain::computed::floor_plan::factory_plan::Factory;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSource;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::step_plan::Step;
use factory_domain::computed::floor_plan::zone::Zone;
use factory_domain::label::Label;

/// The four lines of the mock-up.
pub fn mockup_floor_configuration() -> FloorConfiguration {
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

fn functional_line() -> Line {
    Line {
        name: "Functional requirements".to_string(),
        steps: vec![
            Step {
                name: "Drafting".to_string(),
                place_count: 2,
                expected_days: 5.0,
                ..step("functional::draft")
            },
            Step {
                name: "Validation".to_string(),
                place_count: 2,
                expected_days: 3.0,
                ..step("functional::validation")
            },
        ],
        exits: vec![Exit {
            name: "Closed without development".to_string(),
            label: Label::from("functional::no-dev"),
        }],
        ..line_feeding_development("functional")
    }
}

fn technical_line() -> Line {
    Line {
        name: "Technical requirements".to_string(),
        steps: vec![
            Step {
                name: "Drafting".to_string(),
                place_count: 2,
                expected_days: 5.0,
                ..step("technical::draft")
            },
            Step {
                name: "Validation".to_string(),
                place_count: 1,
                expected_days: 3.0,
                ..step("technical::validation")
            },
        ],
        ..line_feeding_development("technical")
    }
}

fn bugs_line() -> Line {
    Line {
        name: "Client bugs".to_string(),
        steps: vec![
            Step {
                name: "Qualifying".to_string(),
                place_count: 2,
                expected_days: 2.0,
                ..step("support::qualifying")
            },
            Step {
                name: "Reproducing".to_string(),
                place_count: 2,
                expected_days: 2.0,
                ..step("support::reproducing")
            },
        ],
        ..line_feeding_development("bugs")
    }
}

fn development_line() -> Line {
    Line {
        name: "Development".to_string(),
        steps: vec![
            Step {
                name: "Doing".to_string(),
                place_count: 4,
                expected_days: 4.0,
                ..step("dev::doing")
            },
            Step {
                name: "Review".to_string(),
                place_count: 2,
                expected_days: 2.0,
                requires: vec![StepRequirement::MergeRequest, StepRequirement::Reviewer],
                ..step("dev::review")
            },
            Step {
                name: "Test".to_string(),
                place_count: 2,
                expected_days: 3.0,
                ..step("dev::test")
            },
            Step {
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
fn step(label: &str) -> Step {
    Step {
        name: String::new(),
        label: Label::from(label),
        place_count: 1,
        expected_days: 1.0,
        requires: vec![],
    }
}

/// A line of the factory `Main` without a name nor a step yet, that feeds the line `development`. Its main label is
/// `cat::` and its key.
fn line_feeding_development(key: &str) -> Line {
    Line {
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
