use chrono::{DateTime, Utc};
use factory_domain::sync_run::{SyncCounts, SyncRun, SyncState};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use crate::error::StoreError;

/// The result of asking to start a run: at most one run is running at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum StartedRun {
    Started(SyncRun),
    AlreadyRunning(SyncRun),
}

const COLUMNS: &str = "id, started_at, finished_at, state, error_message, work_items_synced, label_changes_synced, merge_requests_synced";

/// Records a run as running, unless one is already running (then that one is returned).
pub async fn start(pool: &PgPool) -> Result<StartedRun, StoreError> {
    let inserted = sqlx::query(&format!(
        "INSERT INTO sync_run DEFAULT VALUES RETURNING {COLUMNS}"
    ))
    .fetch_one(pool)
    .await;
    match inserted {
        Ok(row) => Ok(StartedRun::Started(from_row(&row)?)),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            let row = sqlx::query(&format!(
                "SELECT {COLUMNS} FROM sync_run WHERE state = 'running'"
            ))
            .fetch_one(pool)
            .await?;
            Ok(StartedRun::AlreadyRunning(from_row(&row)?))
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn finish_succeeded(
    pool: &PgPool,
    id: i64,
    counts: SyncCounts,
) -> Result<SyncRun, StoreError> {
    let row = sqlx::query(&format!(
        "UPDATE sync_run SET state = 'succeeded', finished_at = now(), error_message = NULL,
             work_items_synced = $2, label_changes_synced = $3, merge_requests_synced = $4
         WHERE id = $1 RETURNING {COLUMNS}"
    ))
    .bind(id)
    .bind(to_column(counts.work_items))
    .bind(to_column(counts.label_changes))
    .bind(to_column(counts.merge_requests))
    .fetch_one(pool)
    .await?;
    from_row(&row)
}

pub async fn finish_failed(pool: &PgPool, id: i64, message: &str) -> Result<SyncRun, StoreError> {
    let row = sqlx::query(&format!(
        "UPDATE sync_run SET state = 'failed', finished_at = now(), error_message = $2
         WHERE id = $1 RETURNING {COLUMNS}"
    ))
    .bind(id)
    .bind(message)
    .fetch_one(pool)
    .await?;
    from_row(&row)
}

/// Marks runs left `running` by a process that stopped as failed; call once at start-up.
pub async fn fail_interrupted(pool: &PgPool) -> Result<(), StoreError> {
    sqlx::query(
        "UPDATE sync_run SET state = 'failed', finished_at = now(),
             error_message = 'interrupted: the back end stopped while the sync was running'
         WHERE state = 'running'",
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn latest(pool: &PgPool) -> Result<Option<SyncRun>, StoreError> {
    let row = sqlx::query(&format!(
        "SELECT {COLUMNS} FROM sync_run ORDER BY id DESC LIMIT 1"
    ))
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(from_row).transpose()
}

pub async fn last_succeeded(pool: &PgPool) -> Result<Option<SyncRun>, StoreError> {
    let row = sqlx::query(&format!(
        "SELECT {COLUMNS} FROM sync_run WHERE state = 'succeeded' ORDER BY id DESC LIMIT 1"
    ))
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(from_row).transpose()
}

/// When the last succeeded run started; the next run reads what changed since.
pub async fn last_succeeded_started_at(pool: &PgPool) -> Result<Option<DateTime<Utc>>, StoreError> {
    Ok(
        sqlx::query_scalar("SELECT max(started_at) FROM sync_run WHERE state = 'succeeded'")
            .fetch_one(pool)
            .await?,
    )
}

fn to_column(count: u32) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

fn from_row(row: &PgRow) -> Result<SyncRun, StoreError> {
    let state: String = row.try_get("state")?;
    let work_items: Option<i32> = row.try_get("work_items_synced")?;
    let label_changes: Option<i32> = row.try_get("label_changes_synced")?;
    let merge_requests: Option<i32> = row.try_get("merge_requests_synced")?;
    let counts = match (work_items, label_changes, merge_requests) {
        (Some(work_items), Some(label_changes), Some(merge_requests)) => Some(SyncCounts {
            work_items: work_items.max(0) as u32,
            label_changes: label_changes.max(0) as u32,
            merge_requests: merge_requests.max(0) as u32,
        }),
        _ => None,
    };
    Ok(SyncRun {
        id: row.try_get("id")?,
        state: match state.as_str() {
            "running" => SyncState::Running,
            "succeeded" => SyncState::Succeeded,
            "failed" => SyncState::Failed,
            other => {
                return Err(StoreError::UnknownValue {
                    column: "sync_run.state",
                    value: other.to_string(),
                });
            }
        },
        started_at: row.try_get("started_at")?,
        finished_at: row.try_get("finished_at")?,
        error_message: row.try_get("error_message")?,
        counts,
    })
}
