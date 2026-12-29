use factory_application::ports::repositories::synced_work_item_repository::FillOfEmptyRepository;
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use crate::error::StoreError;
use crate::{feature, feature_membership, label_change, merge_request, work_item};

/// Saves a work item with its features, label changes and merge requests in one transaction.
pub async fn save(database: &PgPool, synced_work_item: &SyncedWorkItem) -> Result<(), StoreError> {
    let work_item: &WorkItem = &synced_work_item.work_item;
    let mut transaction: Transaction<Postgres> = database
        .begin()
        .await
        .map_err(while_saving(work_item, "starting"))?;
    save_in_transaction(&mut transaction, synced_work_item).await?;
    transaction
        .commit()
        .await
        .map_err(while_saving(work_item, "committing"))
}

/// Saves all these work items in one transaction, unless one is stored already. A failure halfway leaves none of them.
pub async fn fill_when_none_is_stored(
    database: &PgPool,
    synced_work_items: &[SyncedWorkItem],
) -> Result<FillOfEmptyRepository, StoreError> {
    let mut transaction: Transaction<Postgres> = database.begin().await.map_err(
        StoreError::while_doing("starting to fill the empty table of the work items"),
    )?;
    // Until the end of the transaction whoever saves a work item waits, so none can come after the look. An empty table
    // has no row to lock.
    sqlx::query("LOCK TABLE work_item IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *transaction)
        .await
        .map_err(StoreError::while_doing(
            "locking the table of the work items",
        ))?;
    let is_work_item_stored: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM work_item)")
        .fetch_one(&mut *transaction)
        .await
        .map_err(StoreError::while_doing(
            "looking whether a work item is stored",
        ))?;
    if is_work_item_stored {
        return Ok(FillOfEmptyRepository::WorkItemsAlreadyStored);
    }
    for synced_work_item in synced_work_items {
        save_in_transaction(&mut transaction, synced_work_item).await?;
    }
    transaction.commit().await.map_err(StoreError::while_doing(
        "committing the work items that fill the empty table",
    ))?;
    Ok(FillOfEmptyRepository::Filled)
}

/// Saves a work item with what goes with it, for a caller that begins the transaction and commits it.
async fn save_in_transaction(
    connection: &mut PgConnection,
    synced_work_item: &SyncedWorkItem,
) -> Result<(), StoreError> {
    let work_item: &WorkItem = &synced_work_item.work_item;
    work_item::upsert(&mut *connection, work_item)
        .await
        .map_err(while_saving(work_item, "the work item itself"))?;
    for feature in &synced_work_item.features {
        feature::upsert(&mut *connection, feature)
            .await
            .map_err(while_saving(work_item, "its features"))?;
    }
    let feature_ids: Vec<&str> = synced_work_item
        .features
        .iter()
        .map(|feature: &Feature| feature.id.as_str())
        .collect();
    feature_membership::replace_for_work_item(&mut *connection, work_item.id, &feature_ids)
        .await
        .map_err(while_saving(work_item, "its feature memberships"))?;
    label_change::insert_missing(&mut *connection, &synced_work_item.label_changes)
        .await
        .map_err(while_saving(work_item, "its label changes"))?;
    for merge_request in &synced_work_item.merge_requests {
        merge_request::upsert(&mut *connection, merge_request)
            .await
            .map_err(while_saving(work_item, "its merge requests"))?;
    }
    Ok(())
}

/// Turns the failure of a query into an error saying which part of which work item it was saving.
fn while_saving(
    work_item: &WorkItem,
    saved_part: &str,
) -> impl FnOnce(sqlx::Error) -> StoreError + use<> {
    StoreError::while_doing(format!(
        "saving work item {} ({}#{}): {saved_part}",
        work_item.id, work_item.project_path, work_item.iid
    ))
}
