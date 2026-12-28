//! The HTTP server of the issue factory: the router, the shared state, one file per route under `route/`, and what runs without a request (the configuration to start with, the sync in the background).
//! It must not contain business logic, SQL or GitLab calls: a route or a start calls a command or a query of `factory-application`.

mod api_error;
mod app_state;
mod environment;
pub mod route;
mod server;
mod stored_or_imported_configuration;
mod sync_in_background;

pub use api_error::{ApiError, FailedAction};
pub use app_state::AppState;
pub use environment::{Environment, EnvironmentError};
pub use server::router;
pub use stored_or_imported_configuration::stored_or_imported_configuration;
pub use sync_in_background::sync_in_background;
