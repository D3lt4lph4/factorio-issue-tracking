use factory_domain::synced_work_item::SyncedWorkItem;
use sqlx::PgPool;

use crate::error::StoreError;
use crate::{feature, feature_membership, label_change, merge_request, work_item};

/// Saves a work item with its features, label changes and merge requests in one transaction.
pub async fn save(pool: &PgPool, synced: &SyncedWorkItem) -> Result<(), StoreError> {
    let mut transaction = pool.begin().await?;
    work_item::upsert(&mut transaction, &synced.work_item).await?;
    let mut feature_ids = Vec::new();
    for source_feature in &synced.features {
        feature_ids.push(feature::upsert(&mut transaction, source_feature).await?);
    }
    feature_membership::replace_for_work_item(&mut transaction, synced.work_item.id, &feature_ids)
        .await?;
    label_change::insert_missing(&mut transaction, &synced.label_changes).await?;
    for merge_request in &synced.merge_requests {
        merge_request::upsert(&mut transaction, merge_request).await?;
    }
    transaction.commit().await?;
    Ok(())
}
