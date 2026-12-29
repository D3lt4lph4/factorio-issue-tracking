use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Postgres, Row, Transaction};

use crate::error::StoreError;
use crate::stored_word::StoredWord;

/// Inserts the feature, or updates the one with its id.
/// A feature given without a state (as an issue names its epic) keeps the state and the address it has: only the list
/// of open features tells them.
pub(crate) async fn upsert(
    connection: &mut PgConnection,
    feature: &Feature,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO feature (id, title, web_url, state, synced_at)
         VALUES ($1, $2, $3, $4, now())
         ON CONFLICT (id) DO UPDATE SET
             title = EXCLUDED.title,
             web_url = CASE WHEN EXCLUDED.state IS NULL AND feature.state IS NOT NULL
                            THEN feature.web_url ELSE EXCLUDED.web_url END,
             state = COALESCE(EXCLUDED.state, feature.state),
             synced_at = now()",
    )
    .bind(&feature.id)
    .bind(&feature.title)
    .bind(&feature.web_url)
    .bind(feature.state.map(FeatureState::stored_word))
    .execute(connection)
    .await?;
    Ok(())
}

/// Records which features are open at their source: each one given (its state is `Opened`) is saved, and every other stored feature becomes closed.
pub async fn save_open(database: &PgPool, open_features: &[Feature]) -> Result<(), StoreError> {
    let mut transaction: Transaction<Postgres> = database.begin().await.map_err(
        StoreError::while_doing("starting to save the open features"),
    )?;
    let mut open_feature_ids: Vec<&str> = Vec::new();
    for open_feature in open_features {
        upsert(&mut transaction, open_feature)
            .await
            .map_err(StoreError::while_doing(format!(
                "saving the open feature `{}`",
                open_feature.id
            )))?;
        open_feature_ids.push(&open_feature.id);
    }
    sqlx::query("UPDATE feature SET state = $1 WHERE id <> ALL($2)")
        .bind(FeatureState::Closed.stored_word())
        .bind(&open_feature_ids)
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

/// In the order in which they were first saved.
pub async fn all(database: &PgPool) -> Result<Vec<Feature>, StoreError> {
    sqlx::query("SELECT id, title, web_url, state FROM feature ORDER BY first_saved_rank")
        .try_map(from_row)
        .fetch_all(database)
        .await
        .map_err(StoreError::while_doing("loading the features"))
}

fn from_row(row: PgRow) -> Result<Feature, sqlx::Error> {
    let state_word: Option<String> = row.try_get("state")?;
    Ok(Feature {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        web_url: row.try_get("web_url")?,
        state: state_word
            .map(|word: String| FeatureState::from_stored_word(&word, "state"))
            .transpose()?,
    })
}
