use factory_domain::aggregates::feature::Feature;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// The features copied from GitLab.
pub trait FeatureRepository: Send + Sync {
    /// In the order in which they were first saved.
    fn all(&self) -> BoxFuture<'_, Result<Vec<Feature>, RepositoryError>>;

    /// Saves the features open at the source; every other stored feature becomes closed.
    fn save_open<'a>(
        &'a self,
        open_features: &'a [Feature],
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
}
