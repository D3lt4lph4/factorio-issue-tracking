use factory_domain::feature::{Feature, FeatureAtSource, FeatureState};
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Inserts the feature or updates it by its source reference, and returns its id.
/// A feature given without a state (as an issue names its epic) keeps the state and the address it has: only the list
/// of open features tells them.
pub async fn upsert(
    connection: &mut PgConnection,
    feature: &FeatureAtSource,
) -> Result<i64, StoreError> {
    let id = sqlx::query_scalar(
        "INSERT INTO feature (source_ref, title, web_url, state, synced_at)
         VALUES ($1, $2, $3, $4, now())
         ON CONFLICT (source_ref) DO UPDATE SET
             title = EXCLUDED.title,
             web_url = CASE WHEN EXCLUDED.state IS NULL AND feature.state IS NOT NULL
                            THEN feature.web_url ELSE EXCLUDED.web_url END,
             state = COALESCE(EXCLUDED.state, feature.state),
             synced_at = now()
         RETURNING id",
    )
    .bind(&feature.source_ref)
    .bind(&feature.title)
    .bind(&feature.web_url)
    .bind(feature.state.map(FeatureState::as_str))
    .fetch_one(connection)
    .await?;
    Ok(id)
}

/// Records which features are open at their source: each one given is saved as open, with its title and address,
/// and every other stored feature becomes closed.
pub async fn save_open(pool: &PgPool, open: &[FeatureAtSource]) -> Result<(), StoreError> {
    let mut transaction = pool.begin().await?;
    let mut open_refs: Vec<&str> = Vec::new();
    for feature in open {
        let opened = FeatureAtSource {
            state: Some(FeatureState::Opened),
            ..feature.clone()
        };
        upsert(&mut transaction, &opened).await?;
        open_refs.push(&feature.source_ref);
    }
    sqlx::query("UPDATE feature SET state = $1 WHERE source_ref <> ALL($2)")
        .bind(FeatureState::Closed.as_str())
        .bind(&open_refs)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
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
                state: row
                    .try_get::<Option<String>, _>("state")?
                    .as_deref()
                    .and_then(FeatureState::from_stored),
                synced_at: row.try_get("synced_at")?,
            })
        })
        .collect()
}
