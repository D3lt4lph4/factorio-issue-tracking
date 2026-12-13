/// Everything that can go wrong talking to the database.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(
        "cannot connect to the database (check DATABASE_URL and that Postgres is running): {0}"
    )]
    Connect(sqlx::Error),
    #[error("cannot apply the database migrations: {0}")]
    Migrate(sqlx::migrate::MigrateError),
    #[error("the database query failed: {0}")]
    Query(#[from] sqlx::Error),
    #[error("the database holds `{value}` in {column}, which the program does not know")]
    UnknownValue { column: &'static str, value: String },
}
