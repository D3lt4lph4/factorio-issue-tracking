use chrono::{DateTime, Utc};
use factory_domain::sync_run::{SyncCounts, SyncRun, SyncState};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

use crate::error::StoreError;
use crate::stored_word::StoredWord;

/// What asking for a sync run gave: a run just started, or the one already running, as only one runs at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncRunStart {
    Started(SyncRun),
    AlreadyRunning(SyncRun),
}

const SYNC_RUN_COLUMNS: &str = "id, started_at, finished_at, state, error_message, work_items_synced, label_changes_synced, merge_requests_synced";

/// Records a run as running, unless one is already running (then that one is returned).
pub async fn start(database: &PgPool) -> Result<SyncRunStart, StoreError> {
    let inserted_sync_run = sqlx::query(&format!(
        "INSERT INTO sync_run DEFAULT VALUES RETURNING {SYNC_RUN_COLUMNS}"
    ))
    .try_map(from_row)
    .fetch_one(database)
    .await;
    match inserted_sync_run {
        Ok(sync_run) => Ok(SyncRunStart::Started(sync_run)),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            let running_sync_run = sqlx::query(&format!(
                "SELECT {SYNC_RUN_COLUMNS} FROM sync_run WHERE state = $1"
            ))
            .bind(SyncState::Running.stored_word())
            .try_map(from_row)
            .fetch_one(database)
            .await
            .map_err(StoreError::while_doing("reading the running sync run"))?;
            Ok(SyncRunStart::AlreadyRunning(running_sync_run))
        }
        Err(error) => Err(StoreError::while_doing("recording a new sync run")(error)),
    }
}

pub async fn finish_succeeded(
    database: &PgPool,
    sync_run_id: i64,
    sync_counts: SyncCounts,
) -> Result<SyncRun, StoreError> {
    let while_recording =
        || StoreError::while_doing(format!("recording sync run {sync_run_id} as succeeded"));
    let work_item_count = count_as_sql_integer(sync_counts.work_items).map_err(while_recording())?;
    let label_change_count =
        count_as_sql_integer(sync_counts.label_changes).map_err(while_recording())?;
    let merge_request_count =
        count_as_sql_integer(sync_counts.merge_requests).map_err(while_recording())?;
    sqlx::query(&format!(
        "UPDATE sync_run SET state = $5, finished_at = now(), error_message = NULL,
             work_items_synced = $2, label_changes_synced = $3, merge_requests_synced = $4
         WHERE id = $1 RETURNING {SYNC_RUN_COLUMNS}"
    ))
    .bind(sync_run_id)
    .bind(work_item_count)
    .bind(label_change_count)
    .bind(merge_request_count)
    .bind(SyncState::Succeeded.stored_word())
    .try_map(from_row)
    .fetch_one(database)
    .await
    .map_err(while_recording())
}

pub async fn finish_failed(
    database: &PgPool,
    sync_run_id: i64,
    error_message: &str,
) -> Result<SyncRun, StoreError> {
    sqlx::query(&format!(
        "UPDATE sync_run SET state = $3, finished_at = now(), error_message = $2
         WHERE id = $1 RETURNING {SYNC_RUN_COLUMNS}"
    ))
    .bind(sync_run_id)
    .bind(error_message)
    .bind(SyncState::Failed.stored_word())
    .try_map(from_row)
    .fetch_one(database)
    .await
    .map_err(StoreError::while_doing(format!(
        "recording sync run {sync_run_id} as failed"
    )))
}

/// Marks as failed the runs left `running` by a process that stopped.
pub async fn fail_interrupted(database: &PgPool) -> Result<(), StoreError> {
    sqlx::query(
        "UPDATE sync_run SET state = $1, finished_at = now(),
             error_message = 'interrupted: the back end stopped while the sync was running'
         WHERE state = $2",
    )
    .bind(SyncState::Failed.stored_word())
    .bind(SyncState::Running.stored_word())
    .execute(database)
    .await
    .map_err(StoreError::while_doing(
        "marking the interrupted sync runs as failed",
    ))?;
    Ok(())
}

pub async fn latest(database: &PgPool) -> Result<Option<SyncRun>, StoreError> {
    sqlx::query(&format!(
        "SELECT {SYNC_RUN_COLUMNS} FROM sync_run ORDER BY id DESC LIMIT 1"
    ))
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing("loading the latest sync run"))
}

pub async fn last_succeeded(database: &PgPool) -> Result<Option<SyncRun>, StoreError> {
    sqlx::query(&format!(
        "SELECT {SYNC_RUN_COLUMNS} FROM sync_run WHERE state = $1 ORDER BY id DESC LIMIT 1"
    ))
    .bind(SyncState::Succeeded.stored_word())
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing(
        "loading the last succeeded sync run",
    ))
}

/// When the last succeeded run started; the next run reads what changed since.
pub async fn last_succeeded_started_at(
    database: &PgPool,
) -> Result<Option<DateTime<Utc>>, StoreError> {
    sqlx::query_scalar("SELECT max(started_at) FROM sync_run WHERE state = $1")
        .bind(SyncState::Succeeded.stored_word())
        .fetch_one(database)
        .await
        .map_err(StoreError::while_doing(
            "reading when the last succeeded sync run started",
        ))
}

fn count_as_sql_integer(count: u32) -> Result<i32, sqlx::Error> {
    i32::try_from(count).map_err(|error| sqlx::Error::Encode(error.into()))
}

fn from_row(row: PgRow) -> Result<SyncRun, sqlx::Error> {
    let state_word: String = row.try_get("state")?;
    Ok(SyncRun {
        id: row.try_get("id")?,
        state: SyncState::from_stored_word(&state_word, "state")?,
        started_at: row.try_get("started_at")?,
        finished_at: row.try_get("finished_at")?,
        error_message: row.try_get("error_message")?,
        counts: counts_of_row(&row)?,
    })
}

/// A run has its three counts once it succeeded, and none before.
fn counts_of_row(row: &PgRow) -> Result<Option<SyncCounts>, sqlx::Error> {
    let work_item_count = count_in_column(row, "work_items_synced")?;
    let label_change_count = count_in_column(row, "label_changes_synced")?;
    let merge_request_count = count_in_column(row, "merge_requests_synced")?;
    match (work_item_count, label_change_count, merge_request_count) {
        (Some(work_items), Some(label_changes), Some(merge_requests)) => Ok(Some(SyncCounts {
            work_items,
            label_changes,
            merge_requests,
        })),
        (None, None, None) => Ok(None),
        _ => Err(sqlx::Error::Decode(
            "the sync run holds only some of its three counts".into(),
        )),
    }
}

fn count_in_column(row: &PgRow, column: &str) -> Result<Option<u32>, sqlx::Error> {
    let count: Option<i32> = row.try_get(column)?;
    count
        .map(u32::try_from)
        .transpose()
        .map_err(|error| sqlx::Error::ColumnDecode {
            index: column.to_string(),
            source: error.into(),
        })
}
