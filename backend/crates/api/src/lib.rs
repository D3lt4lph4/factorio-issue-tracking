//! The HTTP server of the issue factory: the router, the shared state, one file per route under `route/`, the configuration in force, and the start-up work (stored or imported configuration, sample data, first sync).
//! It must not contain business logic, SQL or GitLab calls; those live in their own crates.

mod api_error;
mod app_state;
mod configuration_in_force;
mod environment;
pub mod route;
mod seed_sample_work_items;
mod server;
mod stored_or_imported_configuration;
mod sync_in_background;

pub use api_error::{ApiError, FailedAction};
pub use app_state::AppState;
pub use configuration_in_force::{CheckedConfiguration, ConfigurationInForce, FaultyConfiguration};
pub use environment::{Environment, EnvironmentError};
pub use seed_sample_work_items::seed_sample_work_items;
pub use server::router;
pub use stored_or_imported_configuration::{
    StartUpConfigurationError, stored_or_imported_configuration,
};
pub use sync_in_background::{SyncStartError, sync_in_background};
