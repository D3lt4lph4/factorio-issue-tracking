//! The HTTP API: the router, the shared state, the selection an address asks for, the routes under `route/`, what they send under `body/`, and the answer of a failed request.

pub mod api_error;
pub mod app_state;
pub mod body;
pub mod route;
pub mod router;
pub mod selection_in_address;
