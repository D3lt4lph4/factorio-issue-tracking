use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::error::StoreError;

const MAX_CONNECTION_COUNT: u32 = 5;
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);

/// Opens the connection pool, failing after `CONNECTION_TIMEOUT` if the database is unreachable.
pub async fn connect(database_url: &str) -> Result<PgPool, StoreError> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTION_COUNT)
        .acquire_timeout(CONNECTION_TIMEOUT)
        .connect(database_url)
        .await
        .map_err(StoreError::Connect)
}
