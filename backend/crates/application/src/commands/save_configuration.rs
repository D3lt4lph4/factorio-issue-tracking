use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::floor_plan::FloorConfiguration;

use crate::ports::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::ports::repository_error::RepositoryError;

/// A configuration that passed the checks and was saved.
pub struct SavedSoundConfiguration {
    pub saved_floor_configuration: SavedFloorConfiguration,
    pub floor_configuration: FloorConfiguration,
}

/// Why a configuration was not saved.
pub enum ConfigurationNotSaved {
    /// Every fault, at least one.
    Faulty(Vec<PlacedFault>),
    Repository(RepositoryError),
}

/// Saves the configuration as the newest one when it passes every check. The copy that the program holds in memory
/// (`ConfigurationInForce`) is not touched: the caller replaces it.
pub async fn save_configuration(
    floor_configurations: &dyn FloorConfigurationRepository,
    written_floor_configuration: &WrittenFloorConfiguration,
) -> Result<SavedSoundConfiguration, ConfigurationNotSaved> {
    let floor_configuration: FloorConfiguration =
        validate_floor_configuration(written_floor_configuration)
            .map_err(ConfigurationNotSaved::Faulty)?;
    let saved_floor_configuration: SavedFloorConfiguration = floor_configurations
        .save(written_floor_configuration)
        .await
        .map_err(ConfigurationNotSaved::Repository)?;
    Ok(SavedSoundConfiguration {
        saved_floor_configuration,
        floor_configuration,
    })
}
