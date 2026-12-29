//! What the program itself does when another copy runs on its database, with a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "stopped_program/stopped_program.rs"]
mod stopped_program;
#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::process::Output;

use factory_application::ports::program_lock::{HeldProgramLock, ProgramLock};
use factory_postgres::PgPool;
use factory_postgres::program_lock::PostgresProgramLock;

use crate::stopped_program::stopped_program;
use crate::test_database::TestDatabase;

async fn table_count(database: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM pg_tables WHERE schemaname = current_schema()")
        .fetch_one(database)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_second_copy_stops_and_says_that_one_is_running() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let _lock_of_first_copy: Box<dyn HeldProgramLock> =
        PostgresProgramLock::new(test_database.pool.clone())
            .take()
            .await
            .unwrap();
    let second_copy: Output = stopped_program(&test_database.schema).await;
    assert!(!second_copy.status.success());
    let server_log: String = String::from_utf8(second_copy.stderr).unwrap();
    assert!(
        server_log.contains("another copy of the issue factory is running on this database"),
        "{server_log}"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_second_copy_makes_no_table() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create_without_tables().await
    else {
        return;
    };
    let _lock_of_first_copy: Box<dyn HeldProgramLock> =
        PostgresProgramLock::new(test_database.pool.clone())
            .take()
            .await
            .unwrap();
    stopped_program(&test_database.schema).await;
    assert_eq!(table_count(&test_database.pool).await, 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_copy_that_is_alone_makes_its_tables() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create_without_tables().await
    else {
        return;
    };
    stopped_program(&test_database.schema).await;
    assert!(table_count(&test_database.pool).await > 0);
    test_database.drop_schema().await;
}
