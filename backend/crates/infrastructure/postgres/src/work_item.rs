use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::aggregates::synced_work_item::iteration::Iteration;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::label::Label;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Inserts the work item, or updates it when its GitLab id is already stored.
pub(crate) async fn upsert(
    connection: &mut PgConnection,
    work_item: &WorkItem,
) -> Result<(), sqlx::Error> {
    let iteration: Option<&Iteration> = work_item.iteration.as_ref();
    let label_names: Vec<&str> = work_item.labels.iter().map(Label::as_str).collect();
    sqlx::query(
        "INSERT INTO work_item (id, iid, project_path, title, description, state, web_url, assignees,
             iteration_title, iteration_start_date, iteration_due_date, start_date, due_date,
             created_at, updated_at, closed_at, labels, created_by_email, synced_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, now())
         ON CONFLICT (id) DO UPDATE SET
             iid = EXCLUDED.iid, project_path = EXCLUDED.project_path, title = EXCLUDED.title,
             description = EXCLUDED.description, state = EXCLUDED.state, web_url = EXCLUDED.web_url,
             assignees = EXCLUDED.assignees, iteration_title = EXCLUDED.iteration_title,
             iteration_start_date = EXCLUDED.iteration_start_date,
             iteration_due_date = EXCLUDED.iteration_due_date, start_date = EXCLUDED.start_date,
             due_date = EXCLUDED.due_date, created_at = EXCLUDED.created_at,
             updated_at = EXCLUDED.updated_at, closed_at = EXCLUDED.closed_at,
             labels = EXCLUDED.labels, created_by_email = EXCLUDED.created_by_email, synced_at = now()",
    )
    .bind(work_item.id)
    .bind(work_item.iid)
    .bind(&work_item.project_path)
    .bind(&work_item.title)
    .bind(&work_item.description)
    .bind(&work_item.state)
    .bind(&work_item.web_url)
    .bind(&work_item.assignees)
    .bind(iteration.map(|iteration: &Iteration| iteration.title.as_str()))
    .bind(iteration.and_then(|iteration: &Iteration| iteration.start_date))
    .bind(iteration.and_then(|iteration: &Iteration| iteration.due_date))
    .bind(work_item.start_date)
    .bind(work_item.due_date)
    .bind(work_item.created_at)
    .bind(work_item.updated_at)
    .bind(work_item.closed_at)
    .bind(label_names)
    .bind(work_item.created_by_email)
    .execute(connection)
    .await?;
    Ok(())
}

/// Every stored work item, oldest id first.
pub(crate) async fn all(database: &PgPool) -> Result<Vec<WorkItem>, StoreError> {
    sqlx::query("SELECT * FROM work_item ORDER BY id")
        .try_map(from_row)
        .fetch_all(database)
        .await
        .map_err(StoreError::while_doing("loading the work items"))
}

/// `None` when it is not stored. Its row stays locked until the end of the transaction.
pub(crate) async fn locked_with_id(
    connection: &mut PgConnection,
    work_item_id: i64,
) -> Result<Option<WorkItem>, StoreError> {
    sqlx::query("SELECT * FROM work_item WHERE id = $1 FOR UPDATE")
        .bind(work_item_id)
        .try_map(from_row)
        .fetch_optional(connection)
        .await
        .map_err(StoreError::while_doing(format!(
            "loading work item {work_item_id}"
        )))
}

pub async fn count(database: &PgPool) -> Result<i64, StoreError> {
    sqlx::query_scalar("SELECT count(*) FROM work_item")
        .fetch_one(database)
        .await
        .map_err(StoreError::while_doing("counting the work items"))
}

fn from_row(row: PgRow) -> Result<WorkItem, sqlx::Error> {
    let iteration_title: Option<String> = row.try_get("iteration_title")?;
    let iteration_start_date: Option<NaiveDate> = row.try_get("iteration_start_date")?;
    let iteration_due_date: Option<NaiveDate> = row.try_get("iteration_due_date")?;
    let label_names: Vec<String> = row.try_get("labels")?;
    Ok(WorkItem {
        id: row.try_get("id")?,
        iid: row.try_get("iid")?,
        project_path: row.try_get("project_path")?,
        title: row.try_get("title")?,
        description: row.try_get("description")?,
        state: row.try_get("state")?,
        web_url: row.try_get("web_url")?,
        assignees: row.try_get("assignees")?,
        iteration: iteration_title.map(|title: String| Iteration {
            title,
            start_date: iteration_start_date,
            due_date: iteration_due_date,
        }),
        start_date: row.try_get("start_date")?,
        due_date: row.try_get("due_date")?,
        created_at: row.try_get::<DateTime<Utc>, _>("created_at")?,
        updated_at: row.try_get::<DateTime<Utc>, _>("updated_at")?,
        closed_at: row.try_get("closed_at")?,
        labels: label_names.into_iter().map(Label::from).collect(),
        created_by_email: row.try_get("created_by_email")?,
    })
}
