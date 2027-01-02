use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::sync_run::sync_state::SyncState;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use std::num::TryFromIntError;

use crate::error::StoreError;
use crate::repositories::stored_word::StoredWord;

const SYNC_RUN_COLUMNS: &str = "id, started_at, finished_at, state, error_message, work_item_count, label_change_count, merge_request_count";

/// A run that ends just when it refuses another is the only reason to try again.
const MAX_START_ATTEMPT_COUNT: usize = 2;

/// Records a run as running, unless one is already running (then that one is returned). When the running one ends before
/// it is read, a run can start again, as for a caller that arrives a moment later: it is tried once more.
pub async fn start(database: &PgPool) -> Result<SyncRunStart, StoreError> {
    for _ in 0..MAX_START_ATTEMPT_COUNT {
        if let Some(new_sync_run) = insert_unless_one_is_running(database).await? {
            return Ok(SyncRunStart::Started(new_sync_run));
        }
        if let Some(running_sync_run) = running(database).await? {
            return Ok(SyncRunStart::AlreadyRunning(running_sync_run));
        }
    }
    Err(StoreError::while_doing(format!(
        "recording a new sync run: {MAX_START_ATTEMPT_COUNT} times a running one refused it and had ended when it was read"
    ))(sqlx::Error::RowNotFound))
}

/// `None` when the index `sync_run_one_running` refuses the new run because one is running.
async fn insert_unless_one_is_running(database: &PgPool) -> Result<Option<SyncRun>, StoreError> {
    sqlx::query(&format!(
        "INSERT INTO sync_run DEFAULT VALUES ON CONFLICT DO NOTHING RETURNING {SYNC_RUN_COLUMNS}"
    ))
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing("recording a new sync run"))
}

async fn running(database: &PgPool) -> Result<Option<SyncRun>, StoreError> {
    sqlx::query(&format!(
        "SELECT {SYNC_RUN_COLUMNS} FROM sync_run WHERE state = $1"
    ))
    .bind(SyncState::Running.stored_word())
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing("reading the running sync run"))
}

/// Records a running run as succeeded; one that is no longer running stays as it is, and is returned so.
pub async fn finish_succeeded(
    database: &PgPool,
    sync_run_id: i64,
    sync_counts: SyncCounts,
) -> Result<SyncRun, StoreError> {
    let while_recording =
        || StoreError::while_doing(format!("recording sync run {sync_run_id} as succeeded"));
    let work_item_count: i32 =
        count_as_sql_integer(sync_counts.work_item_count).map_err(while_recording())?;
    let label_change_count: i32 =
        count_as_sql_integer(sync_counts.label_change_count).map_err(while_recording())?;
    let merge_request_count: i32 =
        count_as_sql_integer(sync_counts.merge_request_count).map_err(while_recording())?;
    let ended_sync_run: Option<SyncRun> = sqlx::query(&format!(
        "UPDATE sync_run SET state = $5, finished_at = now(), error_message = NULL,
             work_item_count = $2, label_change_count = $3, merge_request_count = $4
         WHERE id = $1 AND state = $6 RETURNING {SYNC_RUN_COLUMNS}"
    ))
    .bind(sync_run_id)
    .bind(work_item_count)
    .bind(label_change_count)
    .bind(merge_request_count)
    .bind(SyncState::Succeeded.stored_word())
    .bind(SyncState::Running.stored_word())
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(while_recording())?;
    match ended_sync_run {
        Some(ended_sync_run) => Ok(ended_sync_run),
        None => run_that_ended_before(database, sync_run_id).await,
    }
}

/// Records a running run as failed; one that is no longer running stays as it is, and is returned so.
pub async fn finish_failed(
    database: &PgPool,
    sync_run_id: i64,
    error_message: &str,
) -> Result<SyncRun, StoreError> {
    let ended_sync_run: Option<SyncRun> = sqlx::query(&format!(
        "UPDATE sync_run SET state = $3, finished_at = now(), error_message = $2
         WHERE id = $1 AND state = $4 RETURNING {SYNC_RUN_COLUMNS}"
    ))
    .bind(sync_run_id)
    .bind(error_message)
    .bind(SyncState::Failed.stored_word())
    .bind(SyncState::Running.stored_word())
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing(format!(
        "recording sync run {sync_run_id} as failed"
    )))?;
    match ended_sync_run {
        Some(ended_sync_run) => Ok(ended_sync_run),
        None => run_that_ended_before(database, sync_run_id).await,
    }
}

async fn run_that_ended_before(database: &PgPool, sync_run_id: i64) -> Result<SyncRun, StoreError> {
    with_id(database, sync_run_id).await?.ok_or_else(|| {
        StoreError::while_doing(format!(
            "reading sync run {sync_run_id}, which is no longer running"
        ))(sqlx::Error::RowNotFound)
    })
}

/// The first one started first.
pub async fn all(database: &PgPool) -> Result<Vec<SyncRun>, StoreError> {
    sqlx::query(&format!(
        "SELECT {SYNC_RUN_COLUMNS} FROM sync_run ORDER BY id"
    ))
    .try_map(from_row)
    .fetch_all(database)
    .await
    .map_err(StoreError::while_doing("loading the sync runs"))
}

/// `None` when no run has this id.
pub async fn with_id(database: &PgPool, sync_run_id: i64) -> Result<Option<SyncRun>, StoreError> {
    sqlx::query(&format!(
        "SELECT {SYNC_RUN_COLUMNS} FROM sync_run WHERE id = $1"
    ))
    .bind(sync_run_id)
    .try_map(from_row)
    .fetch_optional(database)
    .await
    .map_err(StoreError::while_doing(format!(
        "loading sync run {sync_run_id}"
    )))
}

/// Marks as failed the runs noted as `running`, which nothing performs any more.
pub async fn fail_interrupted(database: &PgPool) -> Result<(), StoreError> {
    sqlx::query(
        "UPDATE sync_run SET state = $1, finished_at = now(),
             error_message = 'interrupted: the back end stopped, or could not reach its database, before the sync was recorded as ended'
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

fn count_as_sql_integer(count: u32) -> Result<i32, sqlx::Error> {
    i32::try_from(count).map_err(|error: TryFromIntError| sqlx::Error::Encode(error.into()))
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
    let work_item_count: Option<u32> = count_in_column(row, "work_item_count")?;
    let label_change_count: Option<u32> = count_in_column(row, "label_change_count")?;
    let merge_request_count: Option<u32> = count_in_column(row, "merge_request_count")?;
    match (work_item_count, label_change_count, merge_request_count) {
        (Some(work_item_count), Some(label_change_count), Some(merge_request_count)) => {
            Ok(Some(SyncCounts {
                work_item_count,
                label_change_count,
                merge_request_count,
            }))
        }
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
        .map_err(|error: TryFromIntError| sqlx::Error::ColumnDecode {
            index: column.to_string(),
            source: error.into(),
        })
}
