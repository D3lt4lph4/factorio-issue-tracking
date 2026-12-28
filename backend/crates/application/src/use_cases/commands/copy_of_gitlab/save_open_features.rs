use factory_domain::aggregates::feature::FeatureAtSource;

use crate::ports::repositories::feature_repository::FeatureRepository;
use crate::ports::repositories::repository_error::RepositoryError;

/// Notes which features a sync run found open; every other stored feature becomes closed.
pub async fn save_open_features(
    features: &dyn FeatureRepository,
    open_features_at_source: &[FeatureAtSource],
) -> Result<(), RepositoryError> {
    features.save_open(open_features_at_source).await
}
