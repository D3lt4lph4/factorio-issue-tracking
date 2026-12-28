use factory_application::configuration_in_force::CheckedConfiguration;
use factory_application::ports::machine::first_configuration_file::FirstConfigurationFile;
use factory_application::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;
use factory_application::use_cases::commands::floor_configuration::import_first_configuration::{
    FirstConfigurationImport, ImportFirstConfigurationError, import_first_configuration,
};

/// The configuration to start with: the newest in the database, even when it no longer passes the checks, since it is
/// repaired through the running program. Only a database that holds none imports the file, which must pass them.
pub async fn stored_or_imported_configuration(
    first_configuration_file: &dyn FirstConfigurationFile,
    floor_configurations: &dyn FloorConfigurationRepository,
) -> Result<CheckedConfiguration, ImportFirstConfigurationError> {
    match import_first_configuration(first_configuration_file, floor_configurations).await? {
        FirstConfigurationImport::AlreadySaved(saved_floor_configuration) => {
            tracing::info!(
                "using the stored configuration {}, saved on {} UTC; {} is not read",
                saved_floor_configuration.id,
                saved_floor_configuration
                    .saved_at
                    .format("%Y-%m-%d %H:%M:%S"),
                first_configuration_file.path().display()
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
        FirstConfigurationImport::Imported(saved_floor_configuration) => {
            tracing::info!(
                "the database held no configuration: imported {} as the stored configuration {}",
                first_configuration_file.path().display(),
                saved_floor_configuration.id
            );
            Ok(CheckedConfiguration::of(saved_floor_configuration))
        }
    }
}
