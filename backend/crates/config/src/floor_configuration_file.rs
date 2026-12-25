use indexmap::IndexMap;
use serde::Deserialize;

/// The exact shape of `factory.yaml` before validation; nothing here is checked yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorConfigurationFile {
    #[serde(default)]
    pub gitlab: GitlabFile,
    pub features: FeaturesFile,
    /// Left out, it is reported as a floor without a factory.
    #[serde(default, rename = "factories")]
    pub factory_files: Vec<FactoryFile>,
    /// Order-preserving: lines appear in the order of the file.
    pub lines: IndexMap<String, LineFile>,
    #[serde(default)]
    pub checks: Vec<CheckFile>,
    /// The ore is shown only when the file has this key.
    #[serde(rename = "ore")]
    pub ore_file: Option<OreFile>,
    /// Order-preserving: the first client in the file wins when a work item could belong to two.
    #[serde(default)]
    pub clients: IndexMap<String, ClientFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactoryFile {
    pub name: String,
    /// For example `B2`.
    pub zone: String,
}

/// Where the ore is shown.
#[derive(Debug, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "the factory the ore lies in, for example ore: { factory: Main }, or no `ore` key to show none"
)]
pub struct OreFile {
    #[serde(rename = "factory")]
    pub factory_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientFile {
    pub name: String,
    pub label: Option<String>,
    #[serde(default)]
    pub projects: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineOnlyFile {
    pub client: Option<String>,
    pub by_email: Option<bool>,
    #[serde(default)]
    pub no_other_category: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitlabFile {
    #[serde(default)]
    pub groups: Vec<String>,
    #[serde(default)]
    pub projects: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeaturesFile {
    pub source: String,
    pub prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineFile {
    pub name: String,
    /// Required; left out, it is reported with the name of the line.
    #[serde(rename = "factory")]
    pub factory_name: Option<String>,
    pub category: Option<String>,
    pub only: Option<LineOnlyFile>,
    pub ships_by: Option<String>,
    pub group: Option<String>,
    pub flows: Option<String>,
    #[serde(default)]
    pub steps: Vec<StepFile>,
    #[serde(default)]
    pub exits: Vec<ExitFile>,
    pub storage: Option<StorageFile>,
    #[serde(default)]
    pub parked: Vec<ParkedTankFile>,
    pub feeds: Option<String>,
    pub ends_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepFile {
    pub name: String,
    pub label: String,
    pub places: u32,
    pub expected_days: f64,
    #[serde(default)]
    pub requires: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExitFile {
    pub name: String,
    pub label: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageFile {
    pub name: String,
    pub label: String,
    pub capacity: Option<u32>,
    pub priority_prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParkedTankFile {
    pub name: String,
    pub label: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckFile {
    pub name: String,
    pub applies_to: String,
    pub pattern: String,
}
