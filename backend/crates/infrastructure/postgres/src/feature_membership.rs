use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Makes `feature_ids` exactly the features the work item belongs to.
pub(crate) async fn replace_for_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
    feature_ids: &[&str],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM feature_membership WHERE work_item_id = $1")
        .bind(work_item_id)
        .execute(&mut *connection)
        .await?;
    sqlx::query(
        "INSERT INTO feature_membership (work_item_id, feature_id)
         SELECT $1, feature_id FROM unnest($2::text[]) AS feature_id
         ON CONFLICT DO NOTHING",
    )
    .bind(work_item_id)
    .bind(feature_ids)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Those of one work item come in the order in which its features were first saved.
pub async fn all(database: &PgPool) -> Result<Vec<FeatureMembership>, StoreError> {
    sqlx::query(
        "SELECT feature_membership.work_item_id, feature_membership.feature_id
         FROM feature_membership JOIN feature ON feature.id = feature_membership.feature_id
         ORDER BY feature_membership.work_item_id, feature.first_saved_rank",
    )
    .try_map(from_row)
    .fetch_all(database)
    .await
    .map_err(StoreError::while_doing("loading the feature memberships"))
}

fn from_row(row: PgRow) -> Result<FeatureMembership, sqlx::Error> {
    Ok(FeatureMembership {
        work_item_id: row.try_get("work_item_id")?,
        feature_id: row.try_get("feature_id")?,
    })
}
