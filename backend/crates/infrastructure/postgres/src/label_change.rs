use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;
use crate::stored_word::StoredWord;

/// Stores the changes not stored yet; a change read twice from GitLab stays one row.
pub(crate) async fn insert_missing(
    connection: &mut PgConnection,
    label_changes: &[LabelChange],
) -> Result<(), sqlx::Error> {
    for label_change in label_changes {
        sqlx::query(
            "INSERT INTO label_change (work_item_id, label, action, changed_at)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (work_item_id, label, action, changed_at) DO NOTHING",
        )
        .bind(label_change.work_item_id)
        .bind(label_change.label.as_str())
        .bind(label_change.action.stored_word())
        .bind(label_change.changed_at)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// Every stored change, oldest first.
pub async fn all(database: &PgPool) -> Result<Vec<LabelChange>, StoreError> {
    sqlx::query(
        "SELECT work_item_id, label, action, changed_at FROM label_change ORDER BY changed_at, id",
    )
    .try_map(from_row)
    .fetch_all(database)
    .await
    .map_err(StoreError::while_doing("loading the label changes"))
}

fn from_row(row: PgRow) -> Result<LabelChange, sqlx::Error> {
    let action_word: String = row.try_get("action")?;
    Ok(LabelChange {
        work_item_id: row.try_get("work_item_id")?,
        label: row.try_get::<String, _>("label")?.into(),
        action: LabelAction::from_stored_word(&action_word, "action")?,
        changed_at: row.try_get("changed_at")?,
    })
}
