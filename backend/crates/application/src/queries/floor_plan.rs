use std::sync::Arc;

use factory_domain::computed::floor_plan::FloorPlan;

use crate::configuration_in_force::{ConfigurationInForce, FaultyConfiguration};

/// The configuration in force once it has passed the checks, for drawing.
pub fn floor_plan(
    configuration_in_force: &ConfigurationInForce,
) -> Result<Arc<FloorPlan>, FaultyConfiguration> {
    configuration_in_force.current_floor_configuration()
}
