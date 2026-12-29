use std::collections::HashMap;

use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;
use crate::repositories::copy_of_gitlab::grouped_per_work_item::grouped_per_work_item;

/// Makes these exactly the feature memberships of the work item.
pub(crate) async fn replace_for_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
    feature_memberships: &[FeatureMembership],
) -> Result<(), sqlx::Error> {
    let feature_ids: Vec<&str> = feature_memberships
        .iter()
        .map(|feature_membership: &FeatureMembership| feature_membership.feature_id.as_str())
        .collect();
    sqlx::query("DELETE FROM feature_membership WHERE work_item_id = $1")
        .bind(work_item_id)
        .execute(&mut *connection)
        .await?;
    sqlx::query(
        "INSERT INTO feature_membership (work_item_id, feature_id)
         SELECT $1, feature_id FROM unnest($2::text[]) AS feature_id",
    )
    .bind(work_item_id)
    .bind(feature_ids)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Those of one work item, in the order in which its features were first saved.
pub(crate) async fn of_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
) -> Result<Vec<FeatureMembership>, StoreError> {
    sqlx::query(
        "SELECT feature_membership.feature_id
         FROM feature_membership JOIN feature ON feature.id = feature_membership.feature_id
         WHERE feature_membership.work_item_id = $1
         ORDER BY feature.first_saved_rank",
    )
    .bind(work_item_id)
    .try_map(|row: PgRow| from_row(&row))
    .fetch_all(connection)
    .await
    .map_err(StoreError::while_doing(format!(
        "loading the feature memberships of work item {work_item_id}"
    )))
}

/// Those of each work item, by its id, in the order in which its features were first saved.
pub(crate) async fn of_every_work_item(
    database: &PgPool,
) -> Result<HashMap<i64, Vec<FeatureMembership>>, StoreError> {
    sqlx::query(
        "SELECT feature_membership.work_item_id, feature_membership.feature_id
         FROM feature_membership JOIN feature ON feature.id = feature_membership.feature_id
         ORDER BY feature.first_saved_rank",
    )
    .try_map(|row: PgRow| Ok((row.try_get("work_item_id")?, from_row(&row)?)))
    .fetch_all(database)
    .await
    .map(grouped_per_work_item)
    .map_err(StoreError::while_doing("loading the feature memberships"))
}

fn from_row(row: &PgRow) -> Result<FeatureMembership, sqlx::Error> {
    Ok(FeatureMembership {
        feature_id: row.try_get("feature_id")?,
    })
}
