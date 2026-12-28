//! The parts of a small floor configuration that are the same in all of them, with nothing a check refuses.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenFactory, WrittenFeatureSource, WrittenFloorConfiguration, WrittenGitlabScope,
    WrittenLine, WrittenStep,
};

pub const FACTORY_NAME: &str = "Main";
pub const STEP_LABEL: &str = "place::step";

/// One step and nothing else, in the one factory.
pub fn sound_line(main_label: &str) -> WrittenLine {
    WrittenLine {
        name: "A line".to_string(),
        factory_name: Some(FACTORY_NAME.to_string()),
        main_label: Some(main_label.to_string()),
        only: None,
        ships_by: None,
        group: None,
        steps: vec![written_step(STEP_LABEL)],
        exits: vec![],
        storage: None,
        parked_tanks: vec![],
        feeds: None,
        ends_at: Some("released".to_string()),
    }
}

pub fn written_step(label: &str) -> WrittenStep {
    WrittenStep {
        name: "Step".to_string(),
        label: label.to_string(),
        place_count: 1,
        expected_days: 1.0,
        requires: vec![],
    }
}

/// One factory with these lines, whose keys are `line-1`, `line-2` and so on; no client, check, priority or ore.
pub fn sound_floor_configuration(written_lines: Vec<WrittenLine>) -> WrittenFloorConfiguration {
    WrittenFloorConfiguration {
        gitlab: WrittenGitlabScope::default(),
        features: WrittenFeatureSource {
            source: "epic".to_string(),
            label_prefix: None,
        },
        written_factories: vec![WrittenFactory {
            name: FACTORY_NAME.to_string(),
            zone: "A1".to_string(),
            flows: None,
        }],
        lines: written_lines
            .into_iter()
            .enumerate()
            .map(|(line_index, written_line): (usize, WrittenLine)| {
                (format!("line-{}", line_index + 1), written_line)
            })
            .collect(),
        main_label_priority: vec![],
        checks: vec![],
        written_ore: None,
        clients: [].into(),
    }
}
