use factory_domain::feature_membership::FeatureMembership;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Makes `feature_ids` exactly the features the work item belongs to.
pub async fn replace_for_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
    feature_ids: &[i64],
) -> Result<(), StoreError> {
    sqlx::query("DELETE FROM feature_membership WHERE work_item_id = $1")
        .bind(work_item_id)
        .execute(&mut *connection)
        .await?;
    sqlx::query(
        "INSERT INTO feature_membership (work_item_id, feature_id)
         SELECT $1, feature_id FROM unnest($2::bigint[]) AS feature_id
         ON CONFLICT DO NOTHING",
    )
    .bind(work_item_id)
    .bind(feature_ids)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn all(pool: &PgPool) -> Result<Vec<FeatureMembership>, StoreError> {
    let rows = sqlx::query(
        "SELECT work_item_id, feature_id FROM feature_membership ORDER BY work_item_id, feature_id",
    )
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|row| {
            Ok(FeatureMembership {
                work_item_id: row.try_get("work_item_id")?,
                feature_id: row.try_get("feature_id")?,
            })
        })
        .collect()
}
