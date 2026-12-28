use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::feature::{Feature, FeatureAtSource};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Postgres, Row, Transaction};

use crate::error::StoreError;
use crate::stored_word::StoredWord;

/// Inserts the feature or updates it by its source reference, and returns its id.
/// A feature given without a state (as an issue names its epic) keeps the state and the address it has: only the list
/// of open features tells them.
pub(crate) async fn upsert(
    connection: &mut PgConnection,
    feature_at_source: &FeatureAtSource,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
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
    .bind(&feature_at_source.source_ref)
    .bind(&feature_at_source.title)
    .bind(&feature_at_source.web_url)
    .bind(feature_at_source.state.map(FeatureState::stored_word))
    .fetch_one(connection)
    .await
}

/// Records which features are open at their source: each one given (its state is `Opened`) is saved, and every other stored feature becomes closed.
pub async fn save_open(
    database: &PgPool,
    open_features_at_source: &[FeatureAtSource],
) -> Result<(), StoreError> {
    let mut transaction: Transaction<Postgres> = database.begin().await.map_err(
        StoreError::while_doing("starting to save the open features"),
    )?;
    let mut open_source_refs: Vec<&str> = Vec::new();
    for open_feature in open_features_at_source {
        upsert(&mut transaction, open_feature)
            .await
            .map_err(StoreError::while_doing(format!(
                "saving the open feature `{}`",
                open_feature.source_ref
            )))?;
        open_source_refs.push(&open_feature.source_ref);
    }
    sqlx::query("UPDATE feature SET state = $1 WHERE source_ref <> ALL($2)")
        .bind(FeatureState::Closed.stored_word())
        .bind(&open_source_refs)
        .execute(&mut *transaction)
        .await
        .map_err(StoreError::while_doing(
            "closing the features no longer open",
        ))?;
    transaction
        .commit()
        .await
        .map_err(StoreError::while_doing("committing the open features"))
}

pub async fn all(database: &PgPool) -> Result<Vec<Feature>, StoreError> {
    sqlx::query("SELECT id, source_ref, title, web_url, state, synced_at FROM feature ORDER BY id")
        .try_map(from_row)
        .fetch_all(database)
        .await
        .map_err(StoreError::while_doing("loading the features"))
}

fn from_row(row: PgRow) -> Result<Feature, sqlx::Error> {
    let state_word: Option<String> = row.try_get("state")?;
    Ok(Feature {
        id: row.try_get("id")?,
        source_ref: row.try_get("source_ref")?,
        title: row.try_get("title")?,
        web_url: row.try_get("web_url")?,
        state: state_word
            .map(|word: String| FeatureState::from_stored_word(&word, "state"))
            .transpose()?,
        synced_at: row.try_get("synced_at")?,
    })
}
