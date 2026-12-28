pub mod exit_plan;
pub mod factory_plan;
pub mod feature_source_plan;
pub mod line_destination;
pub mod line_plan;
pub mod parked_tank_plan;
pub mod step_plan;
pub mod storage_plan;
pub mod zone;

use serde::Serialize;
use ts_rs::TS;

use crate::aggregates::floor_configuration::check::Check;
use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use crate::computed::floor_plan::factory_plan::FactoryPlan;
use crate::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use crate::computed::floor_plan::line_plan::LinePlan;
use crate::label::Label;

/// The whole validated configuration: what is read from GitLab, how features are found, the factories and the lines in file order, which main label wins, the checks, and whether and where the ore is shown.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, rename = "FloorConfiguration")]
pub struct FloorPlan {
    pub gitlab: GitlabScope,
    pub feature_source: FeatureSourcePlan,
    /// Each holds at least one line; the lines name the one they stand in.
    pub factories: Vec<FactoryPlan>,
    pub lines: Vec<LinePlan>,
    /// Main labels of lines, none twice: on a work item carrying several, one wins over those after it here. A main
    /// label that is not listed neither wins nor loses.
    pub main_label_priority: Vec<Label>,
    pub checks: Vec<Check>,
    /// The clients the lines may be restricted to, in file order.
    pub clients: Vec<Client>,
    /// The factory where the open work items on no line lie as ore patches, one per subgroup or project of the read groups; `None` shows no ore.
    pub ore_factory_name: Option<String>,
}
