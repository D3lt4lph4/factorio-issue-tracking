//! The Postgres side of the issue factory: the connection pool, the schema migrations, and one file of queries per table
//! (work_item, label_change, merge_request, feature, feature_membership, sync_run, gitlab_scope_part, floor_configuration), plus synced_work_item, which spans four of them.
//! They hold no rule: what is saved is worked out in `domain`, and replaces what was stored.
//! `PostgresRepositories` gives them to the use cases as the repositories they ask for, and `copy_of_gitlab_transaction` as one
//! transaction; `program_lock` keeps a second copy of
//! the program off the database.
//! `repositories::floor_configuration::repair_of_stored_configuration` tells the owner how to repair one the program refuses.
//! It must not contain GitLab code, checks of a configuration or flow calculations.

mod connection;
mod error;
pub mod postgres_repositories;
pub mod program_lock;
pub mod repositories;

pub use connection::connect::connect;
pub use connection::migrate::run_migrations;
pub use error::StoreError;
pub use sqlx::PgPool;
