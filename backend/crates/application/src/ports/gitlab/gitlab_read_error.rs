use std::error::Error;

/// Why something could not be read from GitLab, in the words of the adapter that read it.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GitlabReadError(Box<dyn Error + Send + Sync>);

impl GitlabReadError {
    pub fn new(cause: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self(cause.into())
    }
}
