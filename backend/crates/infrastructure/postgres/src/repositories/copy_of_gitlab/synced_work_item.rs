use std::collections::HashMap;

use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use sqlx::{PgConnection, PgPool};

use crate::error::StoreError;
use crate::repositories::copy_of_gitlab::feature_membership;
use crate::repositories::copy_of_gitlab::label_change;
use crate::repositories::copy_of_gitlab::merge_request;
use crate::repositories::copy_of_gitlab::work_item;

/// Every one, oldest work item id first, in one query for each table.
pub async fn all(database: &PgPool) -> Result<Vec<SyncedWorkItem>, StoreError> {
    let work_items: Vec<WorkItem> = work_item::all(database).await?;
    let mut label_changes: HashMap<i64, Vec<LabelChange>> =
        label_change::of_every_work_item(database).await?;
    let mut merge_requests: HashMap<i64, Vec<MergeRequest>> =
        merge_request::of_every_work_item(database).await?;
    let mut feature_memberships: HashMap<i64, Vec<FeatureMembership>> =
        feature_membership::of_every_work_item(database).await?;
    Ok(work_items
        .into_iter()
        .map(|work_item: WorkItem| SyncedWorkItem {
            label_changes: label_changes.remove(&work_item.id).unwrap_or_default(),
            merge_requests: merge_requests.remove(&work_item.id).unwrap_or_default(),
            feature_memberships: feature_memberships
                .remove(&work_item.id)
                .unwrap_or_default(),
            work_item,
        })
        .collect())
}

/// `None` when it is not stored. Its row stays locked until the end of the transaction, so a second change of the same work
/// item loads it only once the first is saved.
pub(crate) async fn with_id(
    connection: &mut PgConnection,
    work_item_id: i64,
) -> Result<Option<SyncedWorkItem>, StoreError> {
    let Some(work_item): Option<WorkItem> =
        work_item::locked_with_id(&mut *connection, work_item_id).await?
    else {
        return Ok(None);
    };
    Ok(Some(SyncedWorkItem {
        work_item,
        label_changes: label_change::of_work_item(&mut *connection, work_item_id).await?,
        merge_requests: merge_request::of_work_item(&mut *connection, work_item_id).await?,
        feature_memberships: feature_membership::of_work_item(&mut *connection, work_item_id)
            .await?,
    }))
}

/// Whether no work item is stored. Until the end of the transaction whoever saves one waits, so none can come after the
/// look. An empty table has no row to lock.
pub(crate) async fn none_is_stored(connection: &mut PgConnection) -> Result<bool, StoreError> {
    sqlx::query("LOCK TABLE work_item IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *connection)
        .await
        .map_err(StoreError::while_doing(
            "locking the table of the work items",
        ))?;
    sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM work_item)")
        .fetch_one(&mut *connection)
        .await
        .map_err(StoreError::while_doing(
            "looking whether a work item is stored",
        ))
}

/// Makes the rows of the work item exactly what this holds. The features it belongs to must be stored.
pub(crate) async fn save(
    connection: &mut PgConnection,
    synced_work_item: &SyncedWorkItem,
) -> Result<(), StoreError> {
    let work_item: &WorkItem = &synced_work_item.work_item;
    work_item::upsert(&mut *connection, work_item)
        .await
        .map_err(while_saving(work_item, "the work item itself"))?;
    feature_membership::replace_for_work_item(
        &mut *connection,
        work_item.id,
        &synced_work_item.feature_memberships,
    )
    .await
    .map_err(while_saving(work_item, "its feature memberships"))?;
    label_change::replace_for_work_item(
        &mut *connection,
        work_item.id,
        &synced_work_item.label_changes,
    )
    .await
    .map_err(while_saving(work_item, "its label changes"))?;
    merge_request::replace_for_work_item(
        &mut *connection,
        work_item.id,
        &synced_work_item.merge_requests,
    )
    .await
    .map_err(while_saving(work_item, "its merge requests"))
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
