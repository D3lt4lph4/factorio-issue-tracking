//! The HTTP API: the router, the shared state, one file per route under `route/`, and the answer of a failed request.

pub mod api_error;
pub mod app_state;
pub mod route;
pub mod router;
