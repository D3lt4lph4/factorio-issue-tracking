use chrono::{DateTime, Utc};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use crate::error::StoreError;

/// A floor configuration as it was saved.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedFloorConfiguration {
    /// Greater than those of the configurations saved before.
    pub id: i64,
    pub saved_at: DateTime<Utc>,
    /// The configuration as written, as JSON text; whether it passes the checks is not known here.
    pub document: String,
}

const SAVED_CONFIGURATION_COLUMNS: &str = "id, saved_at, document::text AS document";

/// Saves the configuration as the newest one; the earlier ones are kept.
pub async fn save(
    database: &PgPool,
    document: &str,
) -> Result<SavedFloorConfiguration, StoreError> {
    sqlx::query(&format!(
        "INSERT INTO floor_configuration (document) VALUES ($1::json) RETURNING {SAVED_CONFIGURATION_COLUMNS}"
    ))
    .bind(document)
    .try_map(from_row)
    .fetch_one(database)
    .await
    .map_err(StoreError::while_doing("saving a floor configuration"))
}

/// The configuration saved last; `None` when none was ever saved.
pub async fn newest(database: &PgPool) -> Result<Option<SavedFloorConfiguration>, StoreError> {
    sqlx::query(&format!(
        "SELECT {SAVED_CONFIGURATION_COLUMNS} FROM floor_configuration ORDER BY id DESC LIMIT 1"
    ))
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing(
        "loading the newest floor configuration",
    ))
}

fn from_row(row: PgRow) -> Result<SavedFloorConfiguration, sqlx::Error> {
    Ok(SavedFloorConfiguration {
        id: row.try_get("id")?,
        saved_at: row.try_get("saved_at")?,
        document: row.try_get("document")?,
    })
}
