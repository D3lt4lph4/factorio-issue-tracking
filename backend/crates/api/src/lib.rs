//! The HTTP server of the factory: the router, the shared state and one file per route under `route/`.
//! It must not contain business logic, SQL or GitLab calls; those live in their own crates.

mod app_state;
mod environment;
pub mod route;
mod server;

pub use app_state::AppState;
pub use environment::{Environment, EnvironmentError};
pub use server::router;
