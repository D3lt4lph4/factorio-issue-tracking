use std::fmt;

use crate::aggregates::floor_configuration::written_floor_configuration::{
    WrittenClient, WrittenFactory, WrittenFeatureSource, WrittenFloorConfiguration,
    WrittenGitlabScope, WrittenLine, WrittenLineOnly, WrittenStep,
};

use super::asked_work_item::{parse_client_key, parse_created_by_email, projects_path_of_client};

const FACTORY_NAME: &str = "Main";

/// A floor configuration of the model: only what decides the line of a work item.
pub struct AskedFloorConfiguration {
    lines: Vec<AskedLine>,
    main_label_priority: Vec<String>,
}

struct AskedLine {
    key: String,
    main_label: String,
    only_client_key: Option<String>,
    only_by_email: Option<bool>,
}

impl AskedFloorConfiguration {
    pub fn parse(lines: &str, main_label_priority: &str) -> AskedFloorConfiguration {
        AskedFloorConfiguration {
            lines: lines.split(" ; ").map(AskedLine::parse).collect(),
            main_label_priority: main_label_priority
                .split_whitespace()
                .map(str::to_string)
                .collect(),
        }
    }

    /// As the owner would write it. What the model does not have is the same for every configuration and passes every
    /// check: one factory, one step in each line. `client_keys` are the clients of the model.
    pub fn written(&self, client_keys: &[&str]) -> WrittenFloorConfiguration {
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
            lines: self
                .lines
                .iter()
                .map(|line: &AskedLine| (line.key.clone(), line.written()))
                .collect(),
            main_label_priority: self.main_label_priority.clone(),
            checks: vec![],
            written_ore: None,
            clients: client_keys
                .iter()
                .map(|client_key: &&str| (client_key.to_string(), written_client(client_key)))
                .collect(),
        }
    }
}

impl AskedLine {
    fn parse(line: &str) -> AskedLine {
        let words: Vec<&str> = line.split(' ').collect();
        let [key, main_label, only_client, only_by_email]: [&str; 4] =
            words.try_into().unwrap_or_else(|words: Vec<&str>| {
                panic!("a line needs a key, a main label, a client and an origin: {words:?}")
            });
        AskedLine {
            key: key.to_string(),
            main_label: main_label.to_string(),
            only_client_key: parse_client_key(only_client),
            only_by_email: parse_created_by_email(only_by_email),
        }
    }

    fn written(&self) -> WrittenLine {
        let is_restricted: bool = self.only_client_key.is_some() || self.only_by_email.is_some();
        WrittenLine {
            name: self.key.clone(),
            factory_name: Some(FACTORY_NAME.to_string()),
            main_label: Some(self.main_label.clone()),
            only: is_restricted.then(|| WrittenLineOnly {
                client: self.only_client_key.clone(),
                by_email: self.only_by_email,
            }),
            ships_by: None,
            group: None,
            steps: vec![WrittenStep {
                name: "Step".to_string(),
                label: "place::step".to_string(),
                place_count: 1,
                expected_days: 1.0,
                requires: vec![],
            }],
            exits: vec![],
            storage: None,
            parked_tanks: vec![],
            feeds: None,
            ends_at: Some("released".to_string()),
        }
    }
}

/// Told by its projects, not by a label, so that a work item carries the labels it has in the model and no other.
fn written_client(client_key: &str) -> WrittenClient {
    WrittenClient {
        name: client_key.to_string(),
        label: None,
        projects: vec![projects_path_of_client(client_key)],
    }
}

impl fmt::Display for AskedFloorConfiguration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.lines {
            writeln!(formatter, "  {line}")?;
        }
        write!(
            formatter,
            "  main label priority: [{}]",
            self.main_label_priority.join(", ")
        )
    }
}

impl fmt::Display for AskedLine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let client_words: String = match &self.only_client_key {
            Some(client_key) => format!(", only for client {client_key}"),
            None => String::new(),
        };
        let origin_words: &str = match self.only_by_email {
            Some(true) => ", only created by e-mail",
            Some(false) => ", only not created by e-mail",
            None => "",
        };
        write!(
            formatter,
            "{}: main label {}{client_words}{origin_words}",
            self.key, self.main_label
        )
    }
}
