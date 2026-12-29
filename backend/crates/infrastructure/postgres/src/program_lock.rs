//! The lock on one copy of the program, as an advisory lock of Postgres. It belongs to the session of one connection:
//! Postgres lets it go when that connection closes, so also when the program is killed, and no row is left behind.

use std::time::Duration;

use factory_application::ports::program_lock::program_lock_error::ProgramLockError;
use factory_application::ports::program_lock::{HeldProgramLock, ProgramLock};
use futures::future::{BoxFuture, FutureExt};
use sqlx::{Connection, PgConnection, PgPool};

use crate::error::StoreError;

/// Tells this lock from the other advisory locks of the same database, such as that of the migrations. "FACT" in ASCII.
const PROGRAM_LOCK_CLASS: i32 = 0x4641_4354;
/// How long a lost lock can go unseen.
const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_secs(1);

pub struct PostgresProgramLock {
    database: PgPool,
}

/// Holds the lock as long as its connection is open.
struct HeldPostgresProgramLock {
    connection: PgConnection,
}

impl PostgresProgramLock {
    pub fn new(database: PgPool) -> Self {
        Self { database }
    }
}

impl ProgramLock for PostgresProgramLock {
    fn take(&self) -> BoxFuture<'_, Result<Box<dyn HeldProgramLock>, ProgramLockError>> {
        async {
            let held_program_lock: Option<HeldPostgresProgramLock> = take(&self.database)
                .await
                .map_err(|store_error: StoreError| {
                    ProgramLockError::NotAsked(store_error.into())
                })?;
            match held_program_lock {
                Some(held_program_lock) => {
                    Ok(Box::new(held_program_lock) as Box<dyn HeldProgramLock>)
                }
                None => Err(ProgramLockError::AnotherCopyIsRunning),
            }
        }
        .boxed()
    }
}

impl HeldProgramLock for HeldPostgresProgramLock {
    fn lost(mut self: Box<Self>) -> BoxFuture<'static, ProgramLockError> {
        async move {
            loop {
                tokio::time::sleep(PAUSE_BETWEEN_LOOKS).await;
                if let Err(connection_error) = self.connection.ping().await {
                    return ProgramLockError::Lost(connection_error.into());
                }
            }
        }
        .boxed()
    }
}

/// `None` when another session holds it. The lock is on the schema this program works in, not on the whole database:
/// two programs disturb each other when they write to the same tables, and those are in one schema. The program works in
/// the schema `public`, so there one schema is one database; the tests give each a schema of its own, and none waits for
/// another. The schema is there before the first migration, which must not run beside another copy either.
async fn take(database: &PgPool) -> Result<Option<HeldPostgresProgramLock>, StoreError> {
    // Out of the pool, which closes its connections after a while.
    let mut connection: PgConnection = database
        .acquire()
        .await
        .map_err(StoreError::while_doing(
            "opening the connection of the lock on one copy of the program",
        ))?
        .detach();
    let is_taken: bool = sqlx::query_scalar(
        "SELECT pg_try_advisory_lock($1, oid::integer) FROM pg_namespace WHERE nspname = current_schema()",
    )
    .bind(PROGRAM_LOCK_CLASS)
    .fetch_one(&mut connection)
    .await
    .map_err(StoreError::while_doing(
        "taking the lock on one copy of the program",
    ))?;
    Ok(is_taken.then_some(HeldPostgresProgramLock { connection }))
}
