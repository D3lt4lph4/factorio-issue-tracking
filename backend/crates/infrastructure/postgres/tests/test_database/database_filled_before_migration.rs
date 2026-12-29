//! A database filled before one migration, then migrated; used by each test of what a migration keeps.

use std::borrow::Cow;

use factory_postgres::{PgPool, run_migrations};
use sqlx::Executor;
use sqlx::migrate::{Migration, Migrator};

use crate::test_database::TestDatabase;

/// Filled by these statements, once the migrations that come before this one are applied; then every other migration is.
/// `None` when `TEST_DATABASE_URL` is unset.
pub async fn database_filled_before_migration(
    migration_version: i64,
    filling_statements: &str,
) -> Option<TestDatabase> {
    let test_database: TestDatabase = TestDatabase::create_without_tables().await?;
    let database: &PgPool = &test_database.pool;
    migrations_before(migration_version)
        .run(database)
        .await
        .unwrap();
    database.execute(filling_statements).await.unwrap();
    run_migrations(database).await.unwrap();
    Some(test_database)
}

fn migrations_before(migration_version: i64) -> Migrator {
    let every_migration: Migrator = sqlx::migrate!("./migrations");
    let earlier_migrations: Vec<Migration> = every_migration
        .iter()
        .filter(|migration: &&Migration| migration.version < migration_version)
        .cloned()
        .collect();
    Migrator {
        migrations: Cow::Owned(earlier_migrations),
        ..every_migration
    }
}
