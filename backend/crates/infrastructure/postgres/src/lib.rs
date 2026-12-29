//! The Postgres side of the issue factory: the connection pool, the schema migrations, and one file of queries per table
//! (work_item, label_change, merge_request, feature, feature_membership, sync_run, gitlab_scope_part, floor_configuration), plus the two units that span tables (synced_work_item, synced_floor).
//! `PostgresRepositories` gives them to the use cases as the repositories they ask for; `program_lock` keeps a second copy of
//! the program off the database.
//! It must not contain GitLab code, checks of a configuration or flow calculations.

mod connect;
mod error;
pub mod feature;
pub mod feature_membership;
pub mod floor_configuration;
pub mod gitlab_scope_part;
pub mod label_change;
pub mod merge_request;
mod migrate;
pub mod postgres_repositories;
pub mod program_lock;
mod stored_word;
pub mod sync_run;
pub mod synced_floor;
pub mod synced_work_item;
pub mod work_item;

pub use connect::connect;
pub use error::StoreError;
pub use migrate::run_migrations;
pub use sqlx::PgPool;
