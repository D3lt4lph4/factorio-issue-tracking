use std::sync::Arc;

use crate::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};

/// The configuration in force as it was written, with its faults: given even when it has some.
pub fn floor_configuration(
    configuration_in_force: &ConfigurationInForce,
) -> Arc<CheckedConfiguration> {
    configuration_in_force.current()
}
