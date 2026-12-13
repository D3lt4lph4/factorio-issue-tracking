//! The Postgres side of the factory: the connection pool and the schema migrations that run at start-up.
//! It must not contain GitLab code, configuration parsing or flow calculations.

mod connect;
mod error;
mod migrate;

pub use connect::connect;
pub use error::StoreError;
pub use migrate::run_migrations;
pub use sqlx::PgPool;
