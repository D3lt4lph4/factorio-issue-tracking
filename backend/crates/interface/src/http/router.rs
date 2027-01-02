use axum::Router;
use axum::routing::get;

use crate::http::app_state::AppState;
use crate::http::route::floor_configuration::{read_floor_configuration, save_floor_configuration};
use crate::http::route::sync_runs::{read_sync_run, read_sync_runs, start_sync_run};
use crate::http::route::{floor, health};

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
        .route("/api/floor", get(floor::floor))
        .route(
            "/api/sync-runs",
            get(read_sync_runs::read_sync_runs).post(start_sync_run::start_sync_run),
        )
        .route("/api/sync-runs/{id}", get(read_sync_run::read_sync_run))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use axum::extract::Query;
    use axum::http::Uri;
    use serde::de::DeserializeOwned;

    use super::*;
    use crate::http::route::floor_configuration::selection_of_floor_configuration::SelectionOfFloorConfiguration;
    use crate::http::route::sync_runs::selection_of_sync_runs::SelectionOfSyncRuns;
    use crate::http::selection_in_address::SelectionInAddress;

    /// What `http_contract.py` prints from the model, and the health route.
    const CONTRACT: [&str; 10] = [
        "GET /api/floor",
        "GET /api/floor-configuration",
        "GET /api/floor-configuration?only=floor-plan",
        "GET /api/health",
        "GET /api/sync-runs",
        "GET /api/sync-runs?only=last-succeeded-sync-run",
        "GET /api/sync-runs?only=latest-sync-run",
        "GET /api/sync-runs/{id}",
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
        // The router knows no query: an address with one is served by the route of the address alone.
        let methods_and_addresses_of_contract: BTreeSet<String> = CONTRACT
            .iter()
            .map(|route: &&str| route.split('?').next().unwrap().to_string())
            .collect();
        assert_eq!(
            methods_and_addresses(&routes()),
            methods_and_addresses_of_contract
        );
    }

    /// Whether the address knows what this query asks for with `only`, as its route reads it.
    fn knows_selection<Selection: DeserializeOwned>(address: &str, query: &str) -> bool {
        let uri: Uri = format!("{address}?{query}").parse().unwrap();
        Query::<SelectionInAddress<Selection>>::try_from_uri(&uri).is_ok()
    }

    #[test]
    fn each_address_knows_the_selections_that_the_contract_gives_it_alone() {
        let queries_of_contract: BTreeSet<&str> = CONTRACT
            .iter()
            .filter_map(|route: &&str| route.split_once('?'))
            .map(|(_, query): (&str, &str)| query)
            .collect();
        assert_eq!(queries_of_contract.len(), 3);
        for query in queries_of_contract {
            assert_eq!(
                knows_selection::<SelectionOfFloorConfiguration>("/api/floor-configuration", query),
                CONTRACT.contains(&format!("GET /api/floor-configuration?{query}").as_str()),
                "{query}"
            );
            assert_eq!(
                knows_selection::<SelectionOfSyncRuns>("/api/sync-runs", query),
                CONTRACT.contains(&format!("GET /api/sync-runs?{query}").as_str()),
                "{query}"
            );
        }
    }
}
