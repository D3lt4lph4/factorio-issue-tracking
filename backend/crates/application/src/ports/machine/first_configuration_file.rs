use std::path::Path;

use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;

use crate::ports::machine::first_configuration_file_error::FirstConfigurationFileError;

/// The file `factory.yaml`, whose configuration is imported when none was ever saved.
pub trait FirstConfigurationFile: Send + Sync {
    /// Where it is, for the log.
    fn path(&self) -> &Path;

    /// The configuration the file writes, not checked.
    fn written_floor_configuration(
        &self,
    ) -> Result<WrittenFloorConfiguration, FirstConfigurationFileError>;
}
