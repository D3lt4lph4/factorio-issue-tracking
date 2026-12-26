use std::collections::HashMap;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A floor configuration as the user writes it, in the page or in `factory.yaml`: the same keys in both. Nothing here is
/// checked yet; `validate_floor_configuration` makes a `FloorConfiguration` of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenFloorConfiguration {
    #[serde(default)]
    pub gitlab: WrittenGitlabScope,
    pub features: WrittenFeatureSource,
    /// Left out, it is reported as a floor without a factory.
    #[serde(default, rename = "factories")]
    pub written_factories: Vec<WrittenFactory>,
    /// Order-preserving: lines appear in the order written.
    #[ts(as = "HashMap<String, WrittenLine>")]
    pub lines: IndexMap<String, WrittenLine>,
    /// Main labels of lines, the first wins: which one decides the line of a work item that carries several.
    #[serde(default)]
    pub main_label_priority: Vec<String>,
    #[serde(default)]
    pub checks: Vec<WrittenCheck>,
    /// The ore is shown only when this key is written.
    #[serde(rename = "ore", skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub written_ore: Option<WrittenOre>,
    /// Order-preserving: the first client written wins when a work item could belong to two.
    #[serde(default)]
    #[ts(as = "HashMap<String, WrittenClient>")]
    pub clients: IndexMap<String, WrittenClient>,
}

/// One walled factory of the floor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenFactory {
    pub name: String,
    /// For example `B2`.
    pub zone: String,
    /// `right`, `down` or `up`; `right` when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flows: Option<String>,
}

/// Where the ore is shown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(
    deny_unknown_fields,
    expecting = "the factory the ore lies in, for example ore: { factory: Main }, or no `ore` key to show none"
)]
#[ts(export)]
pub struct WrittenOre {
    #[serde(rename = "factory")]
    pub factory_name: String,
}

/// A client, told by a label, by projects, or both.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenClient {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
    #[serde(default)]
    pub projects: Vec<String>,
}

/// Which work items a line takes, among those carrying its main label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenLineOnly {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub client: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub by_email: Option<bool>,
}

/// The full paths of the groups and of the extra projects read from GitLab.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenGitlabScope {
    #[serde(default)]
    pub groups: Vec<String>,
    #[serde(default)]
    pub projects: Vec<String>,
}

/// How features are found in GitLab: `epic`, `parent`, or `label_prefix` with a label prefix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenFeatureSource {
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label_prefix: Option<String>,
}

/// A line with its parts; its key is the one it is listed under.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenLine {
    pub name: String,
    /// Required; left out, it is reported with the name of the line.
    #[serde(rename = "factory", skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub factory_name: Option<String>,
    /// Required; left out, it is reported with the name of the line.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub main_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub only: Option<WrittenLineOnly>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ships_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub group: Option<String>,
    /// Always refused: the factory says it. Read all the same, so that a configuration of an earlier version is converted,
    /// or refused with a message that says where to write it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(skip)]
    pub flows: Option<String>,
    #[serde(default)]
    pub steps: Vec<WrittenStep>,
    #[serde(default)]
    pub exits: Vec<WrittenExit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub storage: Option<WrittenStorage>,
    #[serde(default)]
    pub parked_tanks: Vec<WrittenParkedTank>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub feeds: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ends_at: Option<String>,
}

/// One stage of a line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenStep {
    pub name: String,
    pub label: String,
    pub place_count: u32,
    pub expected_days: f64,
    #[serde(default)]
    pub requires: Vec<String>,
}

/// A way out of a line that is not its last step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenExit {
    pub name: String,
    pub label: String,
}

/// The tank before the first step of a line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenStorage {
    pub name: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub capacity: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub priority_prefix: Option<String>,
}

/// A tank beside a line for its work items set aside.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenParkedTank {
    pub name: String,
    pub label: String,
}

/// A requirement on work items.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct WrittenCheck {
    pub name: String,
    pub applies_to: String,
    pub pattern: String,
}
