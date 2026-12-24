//! The Postgres side of the factory: the connection pool, the schema migrations that run at start-up, and one file of queries per table
//! (work_item, label_change, merge_request, feature, feature_membership, sync_run), plus the two units that span tables (synced_work_item, synced_factory).
//! It must not contain GitLab code, configuration parsing or flow calculations, and returns domain types only.

mod connect;
mod error;
pub mod feature;
pub mod feature_membership;
pub mod label_change;
pub mod merge_request;
mod migrate;
pub mod sync_run;
pub mod synced_factory;
pub mod synced_work_item;
pub mod work_item;

pub use connect::connect;
pub use error::StoreError;
pub use migrate::run_migrations;
pub use sqlx::PgPool;
