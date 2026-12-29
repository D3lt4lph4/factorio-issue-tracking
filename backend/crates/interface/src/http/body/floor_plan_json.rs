//! The validated configuration as the page draws it, and the parts the checks turned into something of their own.

pub mod exit_json;
pub mod factory_json;
pub mod feature_source_json;
pub mod line_destination_json;
pub mod line_json;
pub mod parked_tank_json;
pub mod step_json;
pub mod storage_json;
pub mod zone_json;

use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_configuration_part_json::check_json::CheckJson;
use crate::http::body::floor_configuration_part_json::client_json::ClientJson;
use crate::http::body::floor_configuration_part_json::gitlab_scope_json::GitlabScopeJson;
use crate::http::body::floor_plan_json::factory_json::FactoryJson;
use crate::http::body::floor_plan_json::feature_source_json::FeatureSourceJson;
use crate::http::body::floor_plan_json::line_json::LineJson;

/// The whole validated configuration: what is read from GitLab, how features are found, the factories and the lines in file order, which main label wins, the checks, and whether and where the ore is shown.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "FloorConfiguration")]
pub struct FloorPlanJson {
    pub gitlab: GitlabScopeJson,
    pub feature_source: FeatureSourceJson,
    /// Each holds at least one line; the lines name the one they stand in.
    pub factories: Vec<FactoryJson>,
    pub lines: Vec<LineJson>,
    /// Main labels of lines, none twice: on a work item carrying several, one wins over those after it here. A main
    /// label that is not listed neither wins nor loses.
    pub main_label_priority: Vec<String>,
    pub checks: Vec<CheckJson>,
    /// The clients the lines may be restricted to, in file order.
    pub clients: Vec<ClientJson>,
    /// The factory where the open work items on no line lie as ore patches, one per subgroup or project of the read groups; `None` shows no ore.
    pub ore_factory_name: Option<String>,
}

impl From<FloorPlan> for FloorPlanJson {
    fn from(floor_plan: FloorPlan) -> Self {
        let FloorPlan {
            gitlab,
            feature_source,
            factories,
            lines,
            main_label_priority,
            checks,
            clients,
            ore_factory_name,
        }: FloorPlan = floor_plan;
        Self {
            gitlab: GitlabScopeJson::from(gitlab),
            feature_source: FeatureSourceJson::from(feature_source),
            factories: factories.into_iter().map(FactoryJson::from).collect(),
            lines: lines.into_iter().map(LineJson::from).collect(),
            main_label_priority: main_label_priority
                .into_iter()
                .map(|main_label: Label| main_label.to_string())
                .collect(),
            checks: checks.into_iter().map(CheckJson::from).collect(),
            clients: clients.into_iter().map(ClientJson::from).collect(),
            ore_factory_name,
        }
    }
}
