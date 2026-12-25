//! The floor configuration of the mock-up, with its places and expected days.

use factory_domain::factory::Factory;
use factory_domain::factory_flow::FactoryFlow;
use factory_domain::feature_source::FeatureSource;
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::label::Label;
use factory_domain::line::{Exit, Line, LineDestination, Shipping};
use factory_domain::step::{Step, StepRequirement};
use factory_domain::zone::Zone;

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
        checks: vec![],
        ore_factory_name: None,
        clients: vec![],
    }
}

fn functional_line() -> Line {
    Line {
        key: "functional".to_string(),
        name: "Functional requirements".to_string(),
        steps: vec![
            Step {
                name: "Drafting".to_string(),
                places: 2,
                expected_days: 5.0,
                ..step("functional::draft")
            },
            Step {
                name: "Validation".to_string(),
                places: 2,
                expected_days: 3.0,
                ..step("functional::validation")
            },
        ],
        exits: vec![Exit {
            name: "Closed without development".to_string(),
            label: Label::from("functional::no-dev"),
        }],
        ..line_feeding_development()
    }
}

fn technical_line() -> Line {
    Line {
        key: "technical".to_string(),
        name: "Technical requirements".to_string(),
        steps: vec![
            Step {
                name: "Drafting".to_string(),
                places: 2,
                expected_days: 5.0,
                ..step("technical::draft")
            },
            Step {
                name: "Validation".to_string(),
                places: 1,
                expected_days: 3.0,
                ..step("technical::validation")
            },
        ],
        ..line_feeding_development()
    }
}

fn bugs_line() -> Line {
    Line {
        key: "bugs".to_string(),
        name: "Client bugs".to_string(),
        steps: vec![
            Step {
                name: "Qualifying".to_string(),
                places: 2,
                expected_days: 2.0,
                ..step("support::qualifying")
            },
            Step {
                name: "Reproducing".to_string(),
                places: 2,
                expected_days: 2.0,
                ..step("support::reproducing")
            },
        ],
        ..line_feeding_development()
    }
}

fn development_line() -> Line {
    Line {
        key: "development".to_string(),
        name: "Development".to_string(),
        steps: vec![
            Step {
                name: "Doing".to_string(),
                places: 4,
                expected_days: 4.0,
                ..step("dev::doing")
            },
            Step {
                name: "Review".to_string(),
                places: 2,
                expected_days: 2.0,
                requires: vec![StepRequirement::MergeRequest, StepRequirement::Reviewer],
                ..step("dev::review")
            },
            Step {
                name: "Test".to_string(),
                places: 2,
                expected_days: 3.0,
                ..step("dev::test")
            },
            Step {
                name: "Release".to_string(),
                places: 2,
                expected_days: 2.0,
                ..step("dev::to-release")
            },
        ],
        destination: LineDestination::EndsAt {
            state: "released".to_string(),
        },
        ..line_feeding_development()
    }
}

/// A step of one place, that expects one day and requires nothing, with no name yet.
fn step(label: &str) -> Step {
    Step {
        name: String::new(),
        label: Label::from(label),
        places: 1,
        expected_days: 1.0,
        requires: vec![],
    }
}

/// A line of the factory `Main` without a key, a name nor a step yet, that feeds the line `development`.
fn line_feeding_development() -> Line {
    Line {
        key: String::new(),
        name: String::new(),
        factory_name: "Main".to_string(),
        steps: vec![],
        exits: vec![],
        storage: None,
        category: None,
        only: None,
        group: None,
        parked: vec![],
        ships_by: Shipping::Rocket,
        destination: LineDestination::Feeds {
            line: "development".to_string(),
        },
    }
}
