use factory_domain::computed::floor_plan::FloorPlan;

use crate::configuration_in_force::{ConfigurationInForceError, configuration_in_force};
use crate::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;

/// The configuration in force once it has passed the checks, for drawing.
pub async fn floor_plan(
    floor_configurations: &dyn FloorConfigurationRepository,
) -> Result<FloorPlan, ConfigurationInForceError> {
    Ok(configuration_in_force(floor_configurations)
        .await?
        .floor_plan)
}
