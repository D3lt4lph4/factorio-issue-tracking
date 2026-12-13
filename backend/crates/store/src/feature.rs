use factory_domain::feature::{Feature, FeatureAtSource};
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Inserts the feature or updates it by its source reference, and returns its id.
pub async fn upsert(
    connection: &mut PgConnection,
    feature: &FeatureAtSource,
) -> Result<i64, StoreError> {
    let id = sqlx::query_scalar(
        "INSERT INTO feature (source_ref, title, web_url, state, synced_at)
         VALUES ($1, $2, $3, $4, now())
         ON CONFLICT (source_ref) DO UPDATE SET
             title = EXCLUDED.title, web_url = EXCLUDED.web_url, state = EXCLUDED.state,
             synced_at = now()
         RETURNING id",
    )
    .bind(&feature.source_ref)
    .bind(&feature.title)
    .bind(&feature.web_url)
    .bind(&feature.state)
    .fetch_one(connection)
    .await?;
    Ok(id)
}

pub async fn all(pool: &PgPool) -> Result<Vec<Feature>, StoreError> {
    let rows = sqlx::query(
        "SELECT id, source_ref, title, web_url, state, synced_at FROM feature ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|row| {
            Ok(Feature {
                id: row.try_get("id")?,
                source_ref: row.try_get("source_ref")?,
                title: row.try_get("title")?,
                web_url: row.try_get("web_url")?,
                state: row.try_get("state")?,
                synced_at: row.try_get("synced_at")?,
            })
        })
        .collect()
}
