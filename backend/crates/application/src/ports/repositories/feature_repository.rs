use factory_domain::aggregates::feature::FeatureAtSource;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// The features copied from GitLab.
pub trait FeatureRepository: Send + Sync {
    /// Saves the features open at the source; every other stored feature becomes closed.
    fn save_open<'a>(
        &'a self,
        open_features_at_source: &'a [FeatureAtSource],
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
}
