use factory_domain::aggregates::floor_configuration::FloorConfiguration;

use crate::configuration_in_force::{ConfigurationInForceError, configuration_in_force};
use crate::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;

/// The configuration in force as the owner wrote it.
pub async fn floor_configuration(
    floor_configurations: &dyn FloorConfigurationRepository,
) -> Result<FloorConfiguration, ConfigurationInForceError> {
    Ok(configuration_in_force(floor_configurations)
        .await?
        .floor_configuration)
}
