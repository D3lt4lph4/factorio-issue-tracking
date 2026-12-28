//! Builder of the domain factories the validations are tested on.

use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::computed::floor_plan::factory_plan::Factory;
use factory_domain::computed::floor_plan::zone::Zone;

/// A factory of rows in the zone A1.
pub fn factory(factory_name: &str) -> Factory {
    Factory {
        name: factory_name.to_string(),
        zone: Zone {
            column_number: 1,
            row_number: 1,
        },
        flows: FactoryFlow::Right,
    }
}

pub trait FactoryBuilder {
    fn flowing(self, factory_flow: FactoryFlow) -> Factory;
}

impl FactoryBuilder for Factory {
    fn flowing(mut self, factory_flow: FactoryFlow) -> Factory {
        self.flows = factory_flow;
        self
    }
}

/// Factories of rows of these names, side by side in the first row of zones.
pub fn factories_named(factory_names: &[&str]) -> Vec<Factory> {
    (1..)
        .zip(factory_names)
        .map(|(column_number, factory_name): (u32, &&str)| Factory {
            zone: Zone {
                column_number,
                row_number: 1,
            },
            ..factory(factory_name)
        })
        .collect()
}
