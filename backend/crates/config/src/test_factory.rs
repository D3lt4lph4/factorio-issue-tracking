//! Builder of the domain factories the validations are tested on.

use factory_domain::factory::Factory;
use factory_domain::zone::Zone;

/// Factories of these names, side by side in the first row of zones.
pub fn factories_named(factory_names: &[&str]) -> Vec<Factory> {
    (1..)
        .zip(factory_names)
        .map(|(column_number, factory_name)| Factory {
            name: factory_name.to_string(),
            zone: Zone {
                column_number,
                row_number: 1,
            },
        })
        .collect()
}
