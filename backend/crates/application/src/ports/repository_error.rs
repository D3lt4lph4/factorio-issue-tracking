use std::error::Error;

/// Why a repository could not load or save, in the words of the adapter that keeps it.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct RepositoryError(Box<dyn Error + Send + Sync>);

impl RepositoryError {
    pub fn new(cause: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self(cause.into())
    }
}
