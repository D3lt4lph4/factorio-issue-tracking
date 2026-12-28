//! A database for one test, on the server of `TEST_DATABASE_URL`; used by each test file that needs Postgres.

use sqlx::PgConnection;
use sqlx::pool::PoolConnectionMetadata;
use std::sync::atomic::{AtomicU32, Ordering};

use factory_postgres::PgPool;
use sqlx::Executor;
use sqlx::postgres::{PgPoolOptions, PgQueryResult};

static NEXT_SCHEMA: AtomicU32 = AtomicU32::new(0);

/// A pool on a fresh schema with the migrations applied.
pub struct TestDatabase {
    pub pool: PgPool,
    admin_pool: PgPool,
    schema: String,
}

impl TestDatabase {
    /// `None` when `TEST_DATABASE_URL` is unset.
    pub async fn create() -> Option<Self> {
        let database_url: String = std::env::var("TEST_DATABASE_URL")
            .ok()
            .filter(|database_url: &String| !database_url.is_empty())?;
        let schema: String = format!(
            "test_{}_{}",
            std::process::id(),
            NEXT_SCHEMA.fetch_add(1, Ordering::SeqCst)
        );
        let admin_pool: PgPool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&database_url)
            .await
            .unwrap();
        admin_pool
            .execute(format!("CREATE SCHEMA {schema}").as_str())
            .await
            .unwrap();
        let search_path: String = format!("SET search_path TO {schema}");
        let pool: PgPool = PgPoolOptions::new()
            .max_connections(4)
            .after_connect(
                move |connection: &mut PgConnection, _: PoolConnectionMetadata| {
                    let search_path: String = search_path.clone();
                    Box::pin(async move {
                        connection.execute(search_path.as_str()).await?;
                        Ok(())
                    })
                },
            )
            .connect(&database_url)
            .await
            .unwrap();
        factory_postgres::run_migrations(&pool).await.unwrap();
        Some(Self {
            pool,
            admin_pool,
            schema,
        })
    }

    pub async fn drop_schema(self) {
        self.pool.close().await;
        let _: Result<PgQueryResult, sqlx::Error> = self
            .admin_pool
            .execute(format!("DROP SCHEMA {} CASCADE", self.schema).as_str())
            .await;
    }
}
