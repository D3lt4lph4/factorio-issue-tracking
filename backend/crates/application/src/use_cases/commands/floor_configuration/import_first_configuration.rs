use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::faults_of_floor_configuration::FaultsOfFloorConfiguration;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;

use crate::ports::machine::first_configuration_file::FirstConfigurationFile;
use crate::ports::machine::first_configuration_file_error::FirstConfigurationFileError;
use crate::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::ports::repositories::repository_error::RepositoryError;

/// Whether the configuration of the file was imported; either way, the newest one saved.
pub enum FirstConfigurationImport {
    /// Nothing was imported, and the file was not read. Whether this one still passes the checks is not known here.
    AlreadySaved(SavedFloorConfiguration),
    Imported(SavedFloorConfiguration),
}

/// Why the program has no configuration to start with.
#[derive(Debug, thiserror::Error)]
pub enum ImportFirstConfigurationError {
    #[error("{0}")]
    Repository(#[from] RepositoryError),
    #[error("the database holds no configuration yet, and the first one cannot be imported: {0}")]
    File(#[from] FirstConfigurationFileError),
}

/// Saves the configuration of `factory.yaml`, which must pass the checks, when none was ever saved.
pub async fn import_first_configuration(
    first_configuration_file: &dyn FirstConfigurationFile,
    floor_configurations: &dyn FloorConfigurationRepository,
) -> Result<FirstConfigurationImport, ImportFirstConfigurationError> {
    if let Some(saved_floor_configuration) = floor_configurations.newest().await? {
        return Ok(FirstConfigurationImport::AlreadySaved(
            saved_floor_configuration,
        ));
    }
    let written_floor_configuration: WrittenFloorConfiguration =
        first_configuration_file.written_floor_configuration()?;
    validate_floor_configuration(&written_floor_configuration)
        .map_err(FaultsOfFloorConfiguration)
        .map_err(FirstConfigurationFileError::Faulty)?;
    let saved_floor_configuration: SavedFloorConfiguration = floor_configurations
        .save(&written_floor_configuration)
        .await?;
    Ok(FirstConfigurationImport::Imported(
        saved_floor_configuration,
    ))
}
