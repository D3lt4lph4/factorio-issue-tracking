use crate::configuration_in_force::ConfigurationInForce;
use crate::ports::machine::first_configuration_file::FirstConfigurationFile;
use crate::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::use_cases::commands::floor_configuration::import_first_configuration::{
    FirstConfigurationImport, import_first_configuration,
};
use crate::use_cases::processes::start_up::start_up_process_error::StartUpProcessError;

/// The configuration to start with: the newest in the database, refused when it has a fault. Only a database that holds
/// none imports the file.
pub async fn stored_or_imported_configuration(
    first_configuration_file: &dyn FirstConfigurationFile,
    floor_configurations: &dyn FloorConfigurationRepository,
) -> Result<ConfigurationInForce, StartUpProcessError> {
    let newest_floor_configuration: SavedFloorConfiguration = match import_first_configuration(
        first_configuration_file,
        floor_configurations,
    )
    .await?
    {
        FirstConfigurationImport::AlreadySaved(saved_floor_configuration) => {
            tracing::info!(
                "using the stored configuration {}, saved on {} UTC; {} is not read",
                saved_floor_configuration.id,
                saved_floor_configuration
                    .saved_at
                    .format("%Y-%m-%d %H:%M:%S"),
                first_configuration_file.path().display()
            );
            saved_floor_configuration
        }
        FirstConfigurationImport::Imported(saved_floor_configuration) => {
            tracing::info!(
                "the database held no configuration: imported {} as the stored configuration {}",
                first_configuration_file.path().display(),
                saved_floor_configuration.id
            );
            saved_floor_configuration
        }
    };
    Ok(ConfigurationInForce::of(newest_floor_configuration)?)
}
