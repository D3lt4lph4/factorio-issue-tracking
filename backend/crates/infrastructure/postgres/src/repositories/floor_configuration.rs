pub mod repair_of_stored_configuration;

use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_floor_configuration_document::json_document::floor_configuration_in_document;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use crate::error::StoreError;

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

/// Whether the back end, whose migrations make the table, ever started on this database.
pub async fn table_exists(database: &PgPool) -> Result<bool, StoreError> {
    sqlx::query_scalar("SELECT to_regclass('floor_configuration') IS NOT NULL")
        .fetch_one(database)
        .await
        .map_err(StoreError::while_doing(
            "looking for the table of the floor configurations",
        ))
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
    let document: String = row.try_get("document")?;
    Ok(SavedFloorConfiguration {
        id: row.try_get("id")?,
        saved_at: row.try_get("saved_at")?,
        floor_configuration: floor_configuration_in_document(&document),
    })
}
