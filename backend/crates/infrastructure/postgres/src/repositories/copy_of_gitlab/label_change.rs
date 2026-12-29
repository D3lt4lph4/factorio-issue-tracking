use std::collections::HashMap;

use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;
use crate::repositories::copy_of_gitlab::grouped_per_work_item::grouped_per_work_item;
use crate::repositories::stored_word::StoredWord;

/// Makes these exactly the label changes of the work item. One already stored keeps its row, and with it its place among
/// those of the same instant.
pub(crate) async fn replace_for_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
    label_changes: &[LabelChange],
) -> Result<(), sqlx::Error> {
    let labels: Vec<&str> = label_changes
        .iter()
        .map(|label_change: &LabelChange| label_change.label.as_str())
        .collect();
    let actions: Vec<&str> = label_changes
        .iter()
        .map(|label_change: &LabelChange| label_change.action.stored_word())
        .collect();
    let instants: Vec<DateTime<Utc>> = label_changes
        .iter()
        .map(|label_change: &LabelChange| label_change.changed_at)
        .collect();
    sqlx::query(
        "DELETE FROM label_change WHERE work_item_id = $1 AND (label, action, changed_at) NOT IN
             (SELECT * FROM unnest($2::text[], $3::text[], $4::timestamptz[]))",
    )
    .bind(work_item_id)
    .bind(&labels)
    .bind(&actions)
    .bind(&instants)
    .execute(&mut *connection)
    .await?;
    sqlx::query(
        "INSERT INTO label_change (work_item_id, label, action, changed_at)
         SELECT $1, label, action, changed_at
         FROM unnest($2::text[], $3::text[], $4::timestamptz[])
             WITH ORDINALITY AS held (label, action, changed_at, place)
         ORDER BY place
         ON CONFLICT (work_item_id, label, action, changed_at) DO NOTHING",
    )
    .bind(work_item_id)
    .bind(&labels)
    .bind(&actions)
    .bind(&instants)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Those of one work item, oldest first.
pub(crate) async fn of_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
) -> Result<Vec<LabelChange>, StoreError> {
    sqlx::query(
        "SELECT label, action, changed_at FROM label_change WHERE work_item_id = $1
         ORDER BY changed_at, id",
    )
    .bind(work_item_id)
    .try_map(|row: PgRow| from_row(&row))
    .fetch_all(connection)
    .await
    .map_err(StoreError::while_doing(format!(
        "loading the label changes of work item {work_item_id}"
    )))
}

/// Those of each work item, by its id, oldest first.
pub(crate) async fn of_every_work_item(
    database: &PgPool,
) -> Result<HashMap<i64, Vec<LabelChange>>, StoreError> {
    sqlx::query(
        "SELECT work_item_id, label, action, changed_at FROM label_change ORDER BY changed_at, id",
    )
    .try_map(|row: PgRow| Ok((row.try_get("work_item_id")?, from_row(&row)?)))
    .fetch_all(database)
    .await
    .map(grouped_per_work_item)
    .map_err(StoreError::while_doing("loading the label changes"))
}

fn from_row(row: &PgRow) -> Result<LabelChange, sqlx::Error> {
    let action_word: String = row.try_get("action")?;
    Ok(LabelChange {
        label: row.try_get::<String, _>("label")?.into(),
        action: LabelAction::from_stored_word(&action_word, "action")?,
        changed_at: row.try_get("changed_at")?,
    })
}
