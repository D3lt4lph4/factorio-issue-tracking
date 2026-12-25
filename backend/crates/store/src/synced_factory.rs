use factory_domain::synced_factory::SyncedFactory;
use sqlx::PgPool;

use crate::error::StoreError;
use crate::{feature, feature_membership, label_change, merge_request, work_item};

pub async fn load(database: &PgPool) -> Result<SyncedFactory, StoreError> {
    Ok(SyncedFactory {
        work_items: work_item::all(database).await?,
        label_changes: label_change::all(database).await?,
        merge_requests: merge_request::all(database).await?,
        features: feature::all(database).await?,
        feature_memberships: feature_membership::all(database).await?,
    })
}
