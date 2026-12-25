use serde::Serialize;
use ts_rs::TS;

use crate::check::Check;
use crate::client::Client;
use crate::factory::Factory;
use crate::feature_source::FeatureSource;
use crate::gitlab_scope::GitlabScope;
use crate::line::Line;

/// The whole validated configuration: what is read from GitLab, how features are found, the factories and the lines in file order, the checks, and whether and where the ore is shown.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FloorConfiguration {
    pub gitlab: GitlabScope,
    pub feature_source: FeatureSource,
    /// Each holds at least one line; the lines name the one they stand in.
    pub factories: Vec<Factory>,
    pub lines: Vec<Line>,
    pub checks: Vec<Check>,
    /// The clients the lines may be restricted to, in file order.
    pub clients: Vec<Client>,
    /// Whether the open work items on no line are shown as ore patches, one per subgroup or project of the read groups.
    pub ore: bool,
    /// The name of the factory the ore patches lie in; `None` exactly when the ore is not shown.
    pub ore_factory_name: Option<String>,
}
