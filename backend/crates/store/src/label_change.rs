use factory_domain::label_change::{LabelAction, LabelChange};
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Stores the changes not stored yet; a change read twice from GitLab stays one row.
pub async fn insert_missing(
    connection: &mut PgConnection,
    changes: &[LabelChange],
) -> Result<(), StoreError> {
    for change in changes {
        sqlx::query(
            "INSERT INTO label_change (work_item_id, label, action, changed_at)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (work_item_id, label, action, changed_at) DO NOTHING",
        )
        .bind(change.work_item_id)
        .bind(&change.label)
        .bind(action_name(change.action))
        .bind(change.changed_at)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// Every stored change, oldest first.
pub async fn all(pool: &PgPool) -> Result<Vec<LabelChange>, StoreError> {
    let rows = sqlx::query(
        "SELECT work_item_id, label, action, changed_at FROM label_change ORDER BY changed_at, id",
    )
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|row| {
            let action: String = row.try_get("action")?;
            Ok(LabelChange {
                work_item_id: row.try_get("work_item_id")?,
                label: row.try_get("label")?,
                action: parse_action(&action)?,
                changed_at: row.try_get("changed_at")?,
            })
        })
        .collect()
}

fn action_name(action: LabelAction) -> &'static str {
    match action {
        LabelAction::Added => "added",
        LabelAction::Removed => "removed",
    }
}

fn parse_action(name: &str) -> Result<LabelAction, StoreError> {
    match name {
        "added" => Ok(LabelAction::Added),
        "removed" => Ok(LabelAction::Removed),
        other => Err(StoreError::UnknownValue {
            column: "label_change.action",
            value: other.to_string(),
        }),
    }
}
