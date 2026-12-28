use std::error::Error;
use std::path::PathBuf;

use factory_domain::computed::checks_of_configuration::faults_of_floor_configuration::FaultsOfFloorConfiguration;

/// Why `factory.yaml` gives no configuration to import.
#[derive(Debug, thiserror::Error)]
pub enum FirstConfigurationFileError {
    #[error("cannot read the configuration file {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The text does not have the form of a configuration; the error of the adapter says where.
    #[error("{0}")]
    NotAConfiguration(Box<dyn Error + Send + Sync>),
    #[error("{0}")]
    Faulty(FaultsOfFloorConfiguration),
}
