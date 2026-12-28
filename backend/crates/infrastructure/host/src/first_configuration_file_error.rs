use std::path::PathBuf;

use factory_floor_configuration_document::document_error::DocumentError;

/// Why no configuration could be read from `factory.yaml`.
#[derive(Debug, thiserror::Error)]
pub enum FirstConfigurationFileError {
    #[error("cannot read the configuration file {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error(transparent)]
    Document(#[from] DocumentError),
}
