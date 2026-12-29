use factory_domain::computed::floor_plan::factory_plan::FactoryPlan;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_configuration_part_json::factory_flow_json::FactoryFlowJson;
use crate::http::body::floor_plan_json::zone_json::ZoneJson;

/// One walled factory of the floor, holding the lines that name it, for example `From clients`.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Factory")]
pub struct FactoryJson {
    /// Shown on the floor; it is also the key of the factory: no two factories have the same.
    pub name: String,
    /// Where on the floor the factory stands; no two factories stand in the same.
    pub zone: ZoneJson,
    /// The way every line of the factory runs.
    pub flows: FactoryFlowJson,
}

impl From<FactoryPlan> for FactoryJson {
    fn from(factory_plan: FactoryPlan) -> Self {
        let FactoryPlan { name, zone, flows }: FactoryPlan = factory_plan;
        Self {
            name,
            zone: ZoneJson::from(zone),
            flows: FactoryFlowJson::from(flows),
        }
    }
}
