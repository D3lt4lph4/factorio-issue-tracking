use sqlx::PgPool;

use crate::error::StoreError;

/// Applies the SQL files of `migrations/`, which are embedded in the binary at build time.
pub async fn run_migrations(pool: &PgPool) -> Result<(), StoreError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(StoreError::Migrate)
}
