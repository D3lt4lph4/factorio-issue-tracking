use factory_application::ports::repositories::repository_error::RepositoryError;

/// Everything that can go wrong talking to the database.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(
        "cannot connect to the database (check DATABASE_URL and that Postgres is running): {0}"
    )]
    Connect(sqlx::Error),
    #[error("cannot apply the database migrations: {0}")]
    Migrate(sqlx::migrate::MigrateError),
    /// `action` is what the query was for, for example `loading the merge requests`.
    #[error("the database query failed while {action}: {source}")]
    Query { action: String, source: sqlx::Error },
}

impl StoreError {
    /// Turns the failure of a query into an error saying what the query was for; given to `map_err`.
    pub(crate) fn while_doing(action: impl Into<String>) -> impl FnOnce(sqlx::Error) -> Self {
        let action: String = action.into();
        move |source: sqlx::Error| Self::Query { action, source }
    }
}

impl From<StoreError> for RepositoryError {
    fn from(store_error: StoreError) -> Self {
        Self::new(store_error)
    }
}
