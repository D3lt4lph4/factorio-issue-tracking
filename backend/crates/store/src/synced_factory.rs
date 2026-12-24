use factory_domain::feature::Feature;
use factory_domain::feature_membership::FeatureMembership;
use factory_domain::label_change::LabelChange;
use factory_domain::merge_request::MergeRequest;
use factory_domain::work_item::WorkItem;
use sqlx::PgPool;

use crate::error::StoreError;
use crate::{feature, feature_membership, label_change, merge_request, work_item};

/// Everything the factory floor is computed from, as stored.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FloorData {
    pub work_items: Vec<WorkItem>,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
    pub features: Vec<Feature>,
    pub feature_memberships: Vec<FeatureMembership>,
}

pub async fn load(pool: &PgPool) -> Result<FloorData, StoreError> {
    Ok(FloorData {
        work_items: work_item::all(pool).await?,
        label_changes: label_change::all(pool).await?,
        merge_requests: merge_request::all(pool).await?,
        features: feature::all(pool).await?,
        feature_memberships: feature_membership::all(pool).await?,
    })
}
