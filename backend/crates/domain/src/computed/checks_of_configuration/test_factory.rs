//! Builder of the domain factories the validations are tested on.

use crate::aggregates::floor_configuration::factory_flow::FactoryFlow;
use crate::computed::floor_plan::factory_plan::FactoryPlan;
use crate::computed::floor_plan::zone::Zone;

/// A factory of rows in the zone A1.
pub fn factory(factory_name: &str) -> FactoryPlan {
    FactoryPlan {
        name: factory_name.to_string(),
        zone: Zone {
            column_number: 1,
            row_number: 1,
        },
        flows: FactoryFlow::Right,
    }
}

pub trait FactoryBuilder {
    fn flowing(self, factory_flow: FactoryFlow) -> FactoryPlan;
}

impl FactoryBuilder for FactoryPlan {
    fn flowing(mut self, factory_flow: FactoryFlow) -> FactoryPlan {
        self.flows = factory_flow;
        self
    }
}

/// Factories of rows of these names, side by side in the first row of zones.
pub fn factories_named(factory_names: &[&str]) -> Vec<FactoryPlan> {
    (1..)
        .zip(factory_names)
        .map(|(column_number, factory_name): (u32, &&str)| FactoryPlan {
            zone: Zone {
                column_number,
                row_number: 1,
            },
            ..factory(factory_name)
        })
        .collect()
}
