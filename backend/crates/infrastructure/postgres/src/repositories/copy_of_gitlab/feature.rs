use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Postgres, Row, Transaction};

use crate::error::StoreError;
use crate::repositories::stored_word::StoredWord;

/// Saves each of these features in place of the stored one of its id, if any; the others stay.
pub(crate) async fn save(
    connection: &mut PgConnection,
    features: &[Feature],
) -> Result<(), StoreError> {
    for feature in features {
        upsert(&mut *connection, feature)
            .await
            .map_err(StoreError::while_doing(format!(
                "saving the feature `{}`",
                feature.id
            )))?;
    }
    Ok(())
}

async fn upsert(connection: &mut PgConnection, feature: &Feature) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO feature (id, title, web_url, state, synced_at)
         VALUES ($1, $2, $3, $4, now())
         ON CONFLICT (id) DO UPDATE SET
             title = EXCLUDED.title, web_url = EXCLUDED.web_url, state = EXCLUDED.state,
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
    save(&mut transaction, open_features).await?;
    let open_feature_ids: Vec<&str> = open_features
        .iter()
        .map(|open_feature: &Feature| open_feature.id.as_str())
        .collect();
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

/// Those of these ids that are stored, in the order in which they were first saved. Their rows stay locked until the end of
/// the transaction.
pub(crate) async fn with_ids(
    connection: &mut PgConnection,
    feature_ids: &[&str],
) -> Result<Vec<Feature>, StoreError> {
    sqlx::query(
        "SELECT id, title, web_url, state FROM feature WHERE id = ANY($1)
         ORDER BY first_saved_rank FOR UPDATE",
    )
    .bind(feature_ids)
    .try_map(from_row)
    .fetch_all(connection)
    .await
    .map_err(StoreError::while_doing(format!(
        "loading the features {feature_ids:?}"
    )))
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
