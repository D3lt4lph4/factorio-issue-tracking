use factory_domain::synced_factory::SyncedFactory;
use sqlx::PgPool;

use crate::error::StoreError;
use crate::{feature, feature_membership, label_change, merge_request, work_item};

pub async fn load(pool: &PgPool) -> Result<SyncedFactory, StoreError> {
    Ok(SyncedFactory {
        work_items: work_item::all(pool).await?,
        label_changes: label_change::all(pool).await?,
        merge_requests: merge_request::all(pool).await?,
        features: feature::all(pool).await?,
        feature_memberships: feature_membership::all(pool).await?,
    })
}
