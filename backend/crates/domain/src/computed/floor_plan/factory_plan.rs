use serde::Serialize;
use ts_rs::TS;

use crate::aggregates::floor_configuration::factory_flow::FactoryFlow;
use crate::computed::floor_plan::zone::Zone;

/// One walled factory of the floor, holding the lines that name it, for example `From clients`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "Factory")]
pub struct FactoryPlan {
    /// Shown on the floor; it is also the key of the factory: no two factories have the same.
    pub name: String,
    /// Where on the floor the factory stands; no two factories stand in the same.
    pub zone: Zone,
    /// The way every line of the factory runs.
    pub flows: FactoryFlow,
}

impl FactoryPlan {
    /// Whether it is a factory of columns; otherwise it is one of rows.
    pub fn has_columns(&self) -> bool {
        self.flows != FactoryFlow::Right
    }
}
