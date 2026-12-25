use indexmap::IndexMap;
use serde::Deserialize;

/// The exact shape of `factory.yaml` before validation; nothing here is checked yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorConfigurationFile {
    #[serde(default)]
    pub gitlab: GitlabFile,
    pub features: FeaturesFile,
    /// Order-preserving: lines appear in the order of the file.
    pub lines: IndexMap<String, LineFile>,
    #[serde(default)]
    pub checks: Vec<CheckFile>,
    #[serde(default)]
    pub ore: bool,
    /// Order-preserving: the first client in the file wins when a work item could belong to two.
    #[serde(default)]
    pub clients: IndexMap<String, ClientFile>,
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
