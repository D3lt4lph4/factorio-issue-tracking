use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Inserts the merge request or updates it, and replaces its reviewers.
pub(crate) async fn upsert(
    connection: &mut PgConnection,
    merge_request: &MergeRequest,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO merge_request (id, iid, repository, work_item_id, title, state, web_url,
             created_at, updated_at, merged_at, synced_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now())
         ON CONFLICT (id) DO UPDATE SET
             iid = EXCLUDED.iid, repository = EXCLUDED.repository,
             work_item_id = EXCLUDED.work_item_id, title = EXCLUDED.title, state = EXCLUDED.state,
             web_url = EXCLUDED.web_url, created_at = EXCLUDED.created_at,
             updated_at = EXCLUDED.updated_at, merged_at = EXCLUDED.merged_at, synced_at = now()",
    )
    .bind(merge_request.id)
    .bind(merge_request.iid)
    .bind(&merge_request.repository)
    .bind(merge_request.work_item_id)
    .bind(&merge_request.title)
    .bind(&merge_request.state)
    .bind(&merge_request.web_url)
    .bind(merge_request.created_at)
    .bind(merge_request.updated_at)
    .bind(merge_request.merged_at)
    .execute(&mut *connection)
    .await?;
    sqlx::query("DELETE FROM merge_request_reviewer WHERE merge_request_id = $1")
        .bind(merge_request.id)
        .execute(&mut *connection)
        .await?;
    sqlx::query(
        "INSERT INTO merge_request_reviewer (merge_request_id, username)
         SELECT $1, reviewer FROM unnest($2::text[]) AS reviewer
         ON CONFLICT DO NOTHING",
    )
    .bind(merge_request.id)
    .bind(&merge_request.reviewers)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Every stored merge request, oldest id first, with its reviewers.
pub async fn all(database: &PgPool) -> Result<Vec<MergeRequest>, StoreError> {
    sqlx::query(
        "SELECT id, iid, repository, work_item_id, title, state, web_url, created_at, updated_at,
                merged_at,
                ARRAY(SELECT username FROM merge_request_reviewer
                      WHERE merge_request_id = merge_request.id ORDER BY username) AS reviewers
         FROM merge_request ORDER BY id",
    )
    .try_map(from_row)
    .fetch_all(database)
    .await
    .map_err(StoreError::while_doing("loading the merge requests"))
}

fn from_row(row: PgRow) -> Result<MergeRequest, sqlx::Error> {
    Ok(MergeRequest {
        id: row.try_get("id")?,
        iid: row.try_get("iid")?,
        repository: row.try_get("repository")?,
        work_item_id: row.try_get("work_item_id")?,
        title: row.try_get("title")?,
        state: row.try_get("state")?,
        web_url: row.try_get("web_url")?,
        reviewers: row.try_get("reviewers")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
        merged_at: row.try_get("merged_at")?,
    })
}
