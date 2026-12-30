//! A database for one test, on the server of `TEST_DATABASE_URL`; used by each test file that needs Postgres.
//! A test that needs one and cannot have it fails: it never passes without doing anything.

use sqlx::PgConnection;
use sqlx::pool::PoolConnectionMetadata;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use factory_postgres::PgPool;
use sqlx::postgres::{PgPoolOptions, PgQueryResult};
use sqlx::{Connection, Executor};

static NEXT_SCHEMA: AtomicU32 = AtomicU32::new(0);

/// Longer than a running Postgres takes to accept a connection, even on a busy machine.
const CONNECTION_PATIENCE: Duration = Duration::from_secs(30);
/// What a failure to have a database says to do.
const HOW_TO_GET_A_DATABASE: &str = "Start one with `docker run -d --rm --name factory-test-db -e POSTGRES_PASSWORD=test -p 5544:5432 postgres:17` \
     and set TEST_DATABASE_URL=postgres://postgres:test@localhost:5544/postgres. \
     The tests that need no database run alone with `cargo test -p factory-domain -p factory-application`.";

/// The address of the server the test databases are made on; the test fails when none is given.
pub fn test_database_server_url() -> String {
    std::env::var("TEST_DATABASE_URL")
        .ok()
        .filter(|server_url: &String| !server_url.is_empty())
        .unwrap_or_else(|| {
            panic!(
                "this test needs Postgres, and TEST_DATABASE_URL is not set. {HOW_TO_GET_A_DATABASE}"
            )
        })
}

/// A connection to this server; the test fails at once, with the reason, when it cannot be reached.
async fn connection_to_server(server_url: &str) -> PgConnection {
    let failure: String =
        match tokio::time::timeout(CONNECTION_PATIENCE, PgConnection::connect(server_url)).await {
            Ok(Ok(connection)) => return connection,
            Ok(Err(connection_error)) => connection_error.to_string(),
            Err(_) => format!("no answer within {} s", CONNECTION_PATIENCE.as_secs()),
        };
    panic!(
        "this test needs Postgres, and the server of TEST_DATABASE_URL cannot be reached: {failure}. {HOW_TO_GET_A_DATABASE}"
    )
}

/// A name no other test has, in this run or an earlier one, whose schema may still be there: process ids come back.
fn new_schema_name() -> String {
    let nanoseconds_since_unix_epoch: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!(
        "test_{nanoseconds_since_unix_epoch}_{}_{}",
        std::process::id(),
        NEXT_SCHEMA.fetch_add(1, Ordering::SeqCst)
    )
}

/// A pool on a fresh schema.
pub struct TestDatabase {
    pub pool: PgPool,
    pub schema: String,
    admin_connection: PgConnection,
}

impl TestDatabase {
    /// With the migrations applied.
    pub async fn create() -> Self {
        let test_database: Self = Self::create_without_tables().await;
        factory_postgres::run_migrations(&test_database.pool)
            .await
            .unwrap();
        test_database
    }

    /// As the back end finds it at its first start.
    pub async fn create_without_tables() -> Self {
        let server_url: String = test_database_server_url();
        let schema: String = new_schema_name();
        let mut admin_connection: PgConnection = connection_to_server(&server_url).await;
        admin_connection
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
            .connect(&server_url)
            .await
            .unwrap();
        Self {
            pool,
            schema,
            admin_connection,
        }
    }

    pub async fn drop_schema(mut self) {
        self.pool.close().await;
        let _: Result<PgQueryResult, sqlx::Error> = self
            .admin_connection
            .execute(format!("DROP SCHEMA {} CASCADE", self.schema).as_str())
            .await;
    }
}
