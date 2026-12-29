use std::collections::HashMap;

use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;
use crate::repositories::copy_of_gitlab::grouped_per_work_item::grouped_per_work_item;

/// Makes these exactly the merge requests the work item holds, with their reviewers. The copies other work items hold stay
/// as they are.
pub(crate) async fn replace_for_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
    merge_requests: &[MergeRequest],
) -> Result<(), sqlx::Error> {
    // The reviewers go with them.
    sqlx::query("DELETE FROM merge_request WHERE work_item_id = $1")
        .bind(work_item_id)
        .execute(&mut *connection)
        .await?;
    for merge_request in merge_requests {
        insert(&mut *connection, work_item_id, merge_request).await?;
    }
    Ok(())
}

async fn insert(
    connection: &mut PgConnection,
    work_item_id: i64,
    merge_request: &MergeRequest,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO merge_request (work_item_id, id, iid, repository, title, state, web_url,
             created_at, updated_at, merged_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(work_item_id)
    .bind(merge_request.id)
    .bind(merge_request.iid)
    .bind(&merge_request.repository)
    .bind(&merge_request.title)
    .bind(&merge_request.state)
    .bind(&merge_request.web_url)
    .bind(merge_request.created_at)
    .bind(merge_request.updated_at)
    .bind(merge_request.merged_at)
    .execute(&mut *connection)
    .await?;
    sqlx::query(
        "INSERT INTO merge_request_reviewer (work_item_id, merge_request_id, username)
         SELECT $1, $2, reviewer FROM unnest($3::text[]) AS reviewer
         ON CONFLICT DO NOTHING",
    )
    .bind(work_item_id)
    .bind(merge_request.id)
    .bind(&merge_request.reviewers)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Those one work item holds, oldest id first, with their reviewers.
pub(crate) async fn of_work_item(
    connection: &mut PgConnection,
    work_item_id: i64,
) -> Result<Vec<MergeRequest>, StoreError> {
    sqlx::query(
        "SELECT id, iid, repository, title, state, web_url, created_at, updated_at, merged_at,
                ARRAY(SELECT username FROM merge_request_reviewer
                      WHERE merge_request_reviewer.work_item_id = merge_request.work_item_id
                          AND merge_request_id = merge_request.id
                      ORDER BY username) AS reviewers
         FROM merge_request WHERE work_item_id = $1 ORDER BY id",
    )
    .bind(work_item_id)
    .try_map(|row: PgRow| from_row(&row))
    .fetch_all(connection)
    .await
    .map_err(StoreError::while_doing(format!(
        "loading the merge requests of work item {work_item_id}"
    )))
}

/// Those each work item holds, by its id, oldest id of a merge request first, with their reviewers.
pub(crate) async fn of_every_work_item(
    database: &PgPool,
) -> Result<HashMap<i64, Vec<MergeRequest>>, StoreError> {
    sqlx::query(
        "SELECT work_item_id, id, iid, repository, title, state, web_url, created_at, updated_at,
                merged_at,
                ARRAY(SELECT username FROM merge_request_reviewer
                      WHERE merge_request_reviewer.work_item_id = merge_request.work_item_id
                          AND merge_request_id = merge_request.id
                      ORDER BY username) AS reviewers
         FROM merge_request ORDER BY id",
    )
    .try_map(|row: PgRow| Ok((row.try_get("work_item_id")?, from_row(&row)?)))
    .fetch_all(database)
    .await
    .map(grouped_per_work_item)
    .map_err(StoreError::while_doing("loading the merge requests"))
}

fn from_row(row: &PgRow) -> Result<MergeRequest, sqlx::Error> {
    Ok(MergeRequest {
        id: row.try_get("id")?,
        iid: row.try_get("iid")?,
        repository: row.try_get("repository")?,
        title: row.try_get("title")?,
        state: row.try_get("state")?,
        web_url: row.try_get("web_url")?,
        reviewers: row.try_get("reviewers")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
        merged_at: row.try_get("merged_at")?,
    })
}
