use std::error::Error;

/// Why the program may not run, or no longer run, on its database.
#[derive(Debug, thiserror::Error)]
pub enum ProgramLockError {
    #[error(
        "another copy of the issue factory is running on this database, and only one may: two would mark each other's sync runs as failed and save over each other. Stop the other one, or give this one another database (DATABASE_URL)"
    )]
    AnotherCopyIsRunning,
    #[error("cannot ask the database whether another copy of the issue factory is running: {0}")]
    NotAsked(Box<dyn Error + Send + Sync>),
    #[error(
        "the connection that keeps other copies of the issue factory off this database was lost: another one can start now, so this one stops. Start it again once the database answers ({0})"
    )]
    Lost(Box<dyn Error + Send + Sync>),
}
