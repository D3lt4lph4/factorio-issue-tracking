use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use factory_domain::feature_source::FeatureSource;
use serde_json::json;

use crate::http_api::issue_json::epic_address;
use crate::http_api::page_of_list::page_of_list;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/groups/{group}/epics`: every feature of the world as an open epic when features are epics, none otherwise.
/// The simulator never closes an epic.
pub async fn group_epics(
    State(state): State<SimulatorState>,
    Path(group): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if !state.setup.knows_group(&group) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let world = state.world.lock().expect("the world lock is not poisoned");
    let epics = match state.setup.factory.feature_source {
        FeatureSource::Epic => world
            .features
            .iter()
            .enumerate()
            .map(|(index, feature)| {
                json!({
                    "id": feature.id,
                    "iid": index + 1,
                    "group_id": 1,
                    "title": feature.title,
                    "state": "opened",
                    "web_url": epic_address(&state.setup, index),
                })
            })
            .collect(),
        _ => Vec::new(),
    };
    page_of_list(epics, &query)
}
