use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::iteration::Iteration;
use factory_domain::work_item::WorkItem;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};

use crate::error::StoreError;

/// Inserts the work item, or updates it when its GitLab id is already stored.
pub async fn upsert(connection: &mut PgConnection, item: &WorkItem) -> Result<(), StoreError> {
    let iteration = item.iteration.as_ref();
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
    .bind(item.id)
    .bind(item.iid)
    .bind(&item.project_path)
    .bind(&item.title)
    .bind(&item.description)
    .bind(&item.state)
    .bind(&item.web_url)
    .bind(&item.assignees)
    .bind(iteration.map(|iteration| iteration.title.as_str()))
    .bind(iteration.and_then(|iteration| iteration.start_date))
    .bind(iteration.and_then(|iteration| iteration.due_date))
    .bind(item.start_date)
    .bind(item.due_date)
    .bind(item.created_at)
    .bind(item.updated_at)
    .bind(item.closed_at)
    .bind(&item.labels)
    .bind(item.created_by_email)
    .execute(connection)
    .await?;
    Ok(())
}

/// Every stored work item, oldest id first.
pub async fn all(pool: &PgPool) -> Result<Vec<WorkItem>, StoreError> {
    let rows = sqlx::query(
        "SELECT id, iid, project_path, title, description, state, web_url, assignees,
                iteration_title, iteration_start_date, iteration_due_date, start_date, due_date,
                created_at, updated_at, closed_at, labels, created_by_email
         FROM work_item ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    rows.iter().map(from_row).collect()
}

pub async fn count(pool: &PgPool) -> Result<i64, StoreError> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM work_item")
        .fetch_one(pool)
        .await?)
}

fn from_row(row: &PgRow) -> Result<WorkItem, StoreError> {
    let iteration_title: Option<String> = row.try_get("iteration_title")?;
    let iteration_start_date: Option<NaiveDate> = row.try_get("iteration_start_date")?;
    let iteration_due_date: Option<NaiveDate> = row.try_get("iteration_due_date")?;
    Ok(WorkItem {
        id: row.try_get("id")?,
        iid: row.try_get("iid")?,
        project_path: row.try_get("project_path")?,
        title: row.try_get("title")?,
        description: row.try_get("description")?,
        state: row.try_get("state")?,
        web_url: row.try_get("web_url")?,
        assignees: row.try_get("assignees")?,
        iteration: iteration_title.map(|title| Iteration {
            title,
            start_date: iteration_start_date,
            due_date: iteration_due_date,
        }),
        start_date: row.try_get("start_date")?,
        due_date: row.try_get("due_date")?,
        created_at: row.try_get::<DateTime<Utc>, _>("created_at")?,
        updated_at: row.try_get::<DateTime<Utc>, _>("updated_at")?,
        closed_at: row.try_get("closed_at")?,
        labels: row.try_get("labels")?,
        created_by_email: row.try_get("created_by_email")?,
    })
}
