//! That one copy of the program runs on a database at a time, with a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "test_database/test_database.rs"]
mod test_database;

use std::time::Duration;

use factory_application::ports::program_lock::program_lock_error::ProgramLockError;
use factory_application::ports::program_lock::{HeldProgramLock, ProgramLock};
use factory_postgres::PgPool;
use factory_postgres::program_lock::PostgresProgramLock;

use crate::test_database::TestDatabase;

/// Longer than Postgres takes to see that a connection closed, and than a lost lock goes unseen.
const PATIENCE: Duration = Duration::from_secs(10);

/// What a copy of the program that starts is told.
type AnswerToCopy = Result<Box<dyn HeldProgramLock>, ProgramLockError>;

/// Starts a copy on this database, as far as the lock goes.
async fn lock_taken_on(database: &PgPool) -> AnswerToCopy {
    PostgresProgramLock::new(database.clone()).take().await
}

#[tokio::test]
async fn a_second_copy_is_refused_while_the_first_one_runs() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let _lock_of_first_copy: Box<dyn HeldProgramLock> =
        lock_taken_on(&test_database.pool).await.unwrap();
    assert!(matches!(
        lock_taken_on(&test_database.pool).await,
        Err(ProgramLockError::AnotherCopyIsRunning)
    ));
    test_database.drop_schema().await;
}

#[tokio::test]
async fn of_two_copies_that_start_at_the_same_moment_only_one_runs() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let (one_answer, other_answer): (AnswerToCopy, AnswerToCopy) = tokio::join!(
        lock_taken_on(&test_database.pool),
        lock_taken_on(&test_database.pool)
    );
    assert_ne!(one_answer.is_ok(), other_answer.is_ok());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_copy_can_start_once_the_one_before_it_ended() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let lock_of_first_copy: Box<dyn HeldProgramLock> =
        lock_taken_on(&test_database.pool).await.unwrap();
    drop(lock_of_first_copy);
    // Postgres sees a moment later that the connection closed.
    let next_copy_starts = async {
        while lock_taken_on(&test_database.pool).await.is_err() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(PATIENCE, next_copy_starts)
        .await
        .expect("the lock of a copy that ended was not let go");
    test_database.drop_schema().await;
}

#[tokio::test]
async fn copies_that_work_in_different_schemas_run_side_by_side() {
    let (Some(one_database), Some(other_database)): (Option<TestDatabase>, Option<TestDatabase>) =
        (TestDatabase::create().await, TestDatabase::create().await)
    else {
        return;
    };
    let _lock_of_one_copy: Box<dyn HeldProgramLock> =
        lock_taken_on(&one_database.pool).await.unwrap();
    assert!(lock_taken_on(&other_database.pool).await.is_ok());
    one_database.drop_schema().await;
    other_database.drop_schema().await;
}

/// Ends the sessions holding an advisory lock on the schema of this database, as a restart of Postgres would.
async fn cut_the_connection_of_the_lock(database: &PgPool) {
    let cut_connection_count: i64 = sqlx::query_scalar(
        "SELECT count(pg_terminate_backend(pg_locks.pid))
         FROM pg_locks JOIN pg_namespace ON pg_locks.objid = pg_namespace.oid
         WHERE pg_locks.locktype = 'advisory' AND pg_namespace.nspname = current_schema()",
    )
    .fetch_one(database)
    .await
    .unwrap();
    assert_eq!(cut_connection_count, 1);
}

#[tokio::test]
async fn a_copy_learns_that_it_lost_the_lock_when_its_connection_is_cut() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let held_program_lock: Box<dyn HeldProgramLock> =
        lock_taken_on(&test_database.pool).await.unwrap();
    cut_the_connection_of_the_lock(&test_database.pool).await;
    let program_lock_error: ProgramLockError =
        tokio::time::timeout(PATIENCE, held_program_lock.lost())
            .await
            .expect("the program did not see that it lost the lock");
    assert!(matches!(program_lock_error, ProgramLockError::Lost(_)));
    test_database.drop_schema().await;
}
