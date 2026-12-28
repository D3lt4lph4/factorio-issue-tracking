use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use sqlx::{PgPool, Postgres, Transaction};

use crate::error::StoreError;
use crate::{feature, feature_membership, label_change, merge_request, work_item};

/// Saves a work item with its features, label changes and merge requests in one transaction.
pub async fn save(database: &PgPool, synced_work_item: &SyncedWorkItem) -> Result<(), StoreError> {
    let work_item: &WorkItem = &synced_work_item.work_item;
    let while_saving = |saved_part: &str| {
        StoreError::while_doing(format!(
            "saving work item {} ({}#{}): {saved_part}",
            work_item.id, work_item.project_path, work_item.iid
        ))
    };
    let mut transaction: Transaction<Postgres> =
        database.begin().await.map_err(while_saving("starting"))?;
    work_item::upsert(&mut transaction, work_item)
        .await
        .map_err(while_saving("the work item itself"))?;
    let mut feature_ids: Vec<i64> = Vec::new();
    for feature_at_source in &synced_work_item.features {
        let feature_id: i64 = feature::upsert(&mut transaction, feature_at_source)
            .await
            .map_err(while_saving("its features"))?;
        feature_ids.push(feature_id);
    }
    feature_membership::replace_for_work_item(&mut transaction, work_item.id, &feature_ids)
        .await
        .map_err(while_saving("its feature memberships"))?;
    label_change::insert_missing(&mut transaction, &synced_work_item.label_changes)
        .await
        .map_err(while_saving("its label changes"))?;
    for merge_request in &synced_work_item.merge_requests {
        merge_request::upsert(&mut transaction, merge_request)
            .await
            .map_err(while_saving("its merge requests"))?;
    }
    transaction
        .commit()
        .await
        .map_err(while_saving("committing"))
}
