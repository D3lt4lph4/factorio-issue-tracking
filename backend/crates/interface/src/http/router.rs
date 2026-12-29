use axum::Router;
use axum::routing::{get, post};

use crate::http::app_state::AppState;
use crate::http::route::floor_configuration::{read_floor_configuration, save_floor_configuration};
use crate::http::route::sync_runs::{read_sync_run, start_sync_run};
use crate::http::route::{floor, floor_plan, health, sync_status};

/// The router with every route of the API.
pub fn router(app_state: AppState) -> Router {
    routes().with_state(app_state)
}

/// The contract that follows from the model (`@served` and `@actor owner`), and the health of the program.
fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health::health))
        .route(
            "/api/floor-configuration",
            get(read_floor_configuration::read_floor_configuration)
                .put(save_floor_configuration::save_floor_configuration),
        )
        .route("/api/floor-plan", get(floor_plan::floor_plan))
        .route("/api/floor", get(floor::floor))
        .route("/api/sync-runs", post(start_sync_run::start_sync_run))
        .route("/api/sync-runs/{id}", get(read_sync_run::read_sync_run))
        .route("/api/sync-status", get(sync_status::sync_status))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    /// What `http_contract.py` prints from the model, and the health route.
    const CONTRACT: [&str; 8] = [
        "GET /api/floor",
        "GET /api/floor-configuration",
        "GET /api/floor-plan",
        "GET /api/health",
        "GET /api/sync-runs/{id}",
        "GET /api/sync-status",
        "POST /api/sync-runs",
        "PUT /api/floor-configuration",
    ];

    /// The text between the first `opening` and the `closing` after it.
    fn text_between<'a>(text: &'a str, opening: &str, closing: &str) -> &'a str {
        let (_, after_opening): (&str, &str) = text.split_once(opening).unwrap();
        after_opening.split_once(closing).unwrap().0
    }

    /// Each method and address of the router, for example `GET /api/floor`. axum lists its routes nowhere but in its `Debug`
    /// text: `RouteId(0): MethodRouter { .., allow_header: Bytes(b"GET,HEAD") }`, and further `RouteId(0): "/api/floor"`.
    fn methods_and_addresses(router: &Router<AppState>) -> BTreeSet<String> {
        let router_text: String = format!("{router:?}");
        // After it come the fallbacks, numbered apart.
        let text_of_routes: &str = text_between(&router_text, "path_router: ", "fallback_router: ");
        let texts_of_routes: Vec<&str> = text_of_routes.split("RouteId(").skip(1).collect();
        let mut address_of_route: BTreeMap<&str, &str> = BTreeMap::new();
        for text_of_route in &texts_of_routes {
            let (route_number, described): (&str, &str) = text_of_route.split_once("): ").unwrap();
            if described.starts_with('"') {
                address_of_route.insert(route_number, text_between(described, "\"", "\""));
            }
        }
        let mut methods_and_addresses: BTreeSet<String> = BTreeSet::new();
        for text_of_route in &texts_of_routes {
            let (route_number, described): (&str, &str) = text_of_route.split_once("): ").unwrap();
            if described.starts_with("MethodRouter") {
                let address: &str = address_of_route[route_number];
                methods_and_addresses.extend(
                    text_between(described, "allow_header: Bytes(b\"", "\"")
                        .split(',')
                        // axum answers it wherever it answers GET.
                        .filter(|method: &&str| *method != "HEAD")
                        .map(|method: &str| format!("{method} {address}")),
                );
            }
        }
        methods_and_addresses
    }

    #[test]
    fn the_routes_are_exactly_those_of_the_contract() {
        assert_eq!(
            methods_and_addresses(&routes()),
            BTreeSet::from(CONTRACT.map(str::to_string))
        );
    }
}
