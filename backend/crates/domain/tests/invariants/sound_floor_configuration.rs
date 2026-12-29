//! The parts of a small floor configuration that are the same in all of them, with nothing a check refuses.

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::factory::Factory;
use factory_domain::aggregates::floor_configuration::feature_source::FeatureSource;
use factory_domain::aggregates::floor_configuration::feature_source_kind::FeatureSourceKind;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::aggregates::floor_configuration::step::Step;
use factory_domain::label::Label;

pub const FACTORY_NAME: &str = "Main";
pub const STEP_LABEL: &str = "place::step";

/// One step and nothing else, in the one factory. Its key is to be replaced when another line stands beside it.
pub fn sound_line(main_label: &str) -> Line {
    Line {
        key: "line".to_string(),
        name: "A line".to_string(),
        factory_name: Some(FACTORY_NAME.to_string()),
        main_label: Some(Label::from(main_label)),
        only: None,
        ships_by: None,
        group: None,
        steps: vec![step(STEP_LABEL)],
        exits: vec![],
        storage: None,
        parked_tanks: vec![],
        feeds: None,
        ends_at: Some("released".to_string()),
    }
}

pub fn step(label: &str) -> Step {
    Step {
        name: "Step".to_string(),
        label: Label::from(label),
        place_count: 1,
        expected_days: 1.0,
        requires: vec![],
    }
}

/// One factory with these lines, whose keys are `line-1`, `line-2` and so on; no client, check, priority or ore.
pub fn sound_floor_configuration(lines: Vec<Line>) -> FloorConfiguration {
    FloorConfiguration {
        gitlab: GitlabScope::default(),
        feature_source: FeatureSource {
            kind: FeatureSourceKind::Epic,
            label_prefix: None,
        },
        factories: vec![Factory {
            name: FACTORY_NAME.to_string(),
            zone: "A1".to_string(),
            flows: None,
        }],
        lines: lines
            .into_iter()
            .enumerate()
            .map(|(line_index, line): (usize, Line)| Line {
                key: format!("line-{}", line_index + 1),
                ..line
            })
            .collect(),
        main_label_priority: vec![],
        checks: vec![],
        ore_factory_name: None,
        clients: vec![],
    }
}
