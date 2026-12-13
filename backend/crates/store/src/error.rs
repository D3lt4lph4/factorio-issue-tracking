/// Everything that can go wrong talking to the database at start-up.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(
        "cannot connect to the database (check DATABASE_URL and that Postgres is running): {0}"
    )]
    Connect(sqlx::Error),
    #[error("cannot apply the database migrations: {0}")]
    Migrate(sqlx::migrate::MigrateError),
}
