use std::path::Path;

use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::faults_of_floor_configuration::FaultsOfFloorConfiguration;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_floor_configuration_document::document_error::DocumentError;
use factory_floor_configuration_document::json_document::document_of;
use factory_host::factory_yaml_file::load_written_floor_configuration;
use factory_host::first_configuration_file_error::FirstConfigurationFileError;
use factory_postgres::floor_configuration::SavedFloorConfiguration;
use factory_postgres::{PgPool, StoreError, floor_configuration};

use crate::configuration_in_force::CheckedConfiguration;

/// Why the program has no configuration to start with.
#[derive(Debug, thiserror::Error)]
pub enum StartUpConfigurationError {
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("the database holds no configuration yet, and the first one cannot be imported: {0}")]
    Import(#[from] FirstConfigurationFileError),
}

/// The configuration to start with: the newest in the database, even when it no longer passes the checks, since it is
/// repaired through the running program. Only a database that holds none imports the file, which must pass them.
pub async fn stored_or_imported_configuration(
    database: &PgPool,
    file_path: &Path,
) -> Result<CheckedConfiguration, StartUpConfigurationError> {
    let Some(saved_floor_configuration): Option<SavedFloorConfiguration> =
        floor_configuration::newest(database).await?
    else {
        return imported_configuration(database, file_path).await;
    };
    tracing::info!(
        "using the stored configuration {}, saved on {} UTC; {} is not read",
        saved_floor_configuration.id,
        saved_floor_configuration
            .saved_at
            .format("%Y-%m-%d %H:%M:%S"),
        file_path.display()
    );
    let checked_configuration: CheckedConfiguration =
        CheckedConfiguration::of(saved_floor_configuration);
    for placed_fault in checked_configuration.placed_faults() {
        tracing::error!(
            "checking the stored configuration {}: {placed_fault}; there is no floor until a repaired one is saved",
            checked_configuration.saved_floor_configuration.id
        );
    }
    Ok(checked_configuration)
}

async fn imported_configuration(
    database: &PgPool,
    file_path: &Path,
) -> Result<CheckedConfiguration, StartUpConfigurationError> {
    let written_floor_configuration: WrittenFloorConfiguration =
        load_written_floor_configuration(file_path)?;
    validate_floor_configuration(&written_floor_configuration)
        .map_err(FaultsOfFloorConfiguration)
        .map_err(DocumentError::Faulty)
        .map_err(FirstConfigurationFileError::from)?;
    let saved_floor_configuration: SavedFloorConfiguration =
        floor_configuration::save(database, &document_of(&written_floor_configuration)).await?;
    tracing::info!(
        "the database held no configuration: imported {} as the stored configuration {}",
        file_path.display(),
        saved_floor_configuration.id
    );
    Ok(CheckedConfiguration::of(saved_floor_configuration))
}
