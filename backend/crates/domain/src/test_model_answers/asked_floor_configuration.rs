use std::fmt;

use crate::aggregates::floor_configuration::FloorConfiguration;
use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::factory::Factory;
use crate::aggregates::floor_configuration::feature_source::FeatureSource;
use crate::aggregates::floor_configuration::feature_source_kind::FeatureSourceKind;
use crate::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use crate::aggregates::floor_configuration::line::Line;
use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::aggregates::floor_configuration::step::Step;
use crate::label::Label;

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
    pub fn floor_configuration(&self, client_keys: &[&str]) -> FloorConfiguration {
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
            lines: self.lines.iter().map(AskedLine::line).collect(),
            main_label_priority: self
                .main_label_priority
                .iter()
                .map(|main_label: &String| Label::from(main_label.as_str()))
                .collect(),
            checks: vec![],
            ore_factory_name: None,
            clients: client_keys
                .iter()
                .map(|client_key: &&str| client(client_key))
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

    fn line(&self) -> Line {
        let is_restricted: bool = self.only_client_key.is_some() || self.only_by_email.is_some();
        Line {
            key: self.key.clone(),
            name: self.key.clone(),
            factory_name: Some(FACTORY_NAME.to_string()),
            main_label: Some(Label::from(self.main_label.as_str())),
            only: is_restricted.then(|| LineOnly {
                client: self.only_client_key.clone(),
                by_email: self.only_by_email,
            }),
            ships_by: None,
            group: None,
            steps: vec![Step {
                name: "Step".to_string(),
                label: Label::from("place::step"),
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
fn client(client_key: &str) -> Client {
    Client {
        key: client_key.to_string(),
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
