use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::http_api::page_of_list::page_of_list;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/projects/{project}/issues/{iid}/resource_label_events`: every label added or removed on the issue, oldest first.
pub async fn label_events_of_issue(
    State(state): State<SimulatorState>,
    Path((project, iid)): Path<(String, i64)>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let world = state.world.lock().expect("the world lock is not poisoned");
    let Some(issue) = world.issue_in_project(&project, iid) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let events = world
        .label_changes
        .iter()
        .filter(|change| change.issue_id == issue.id)
        .map(|change| {
            json!({
                "id": change.id,
                "user": null,
                "created_at": change.at,
                "resource_type": "Issue",
                "resource_id": issue.id,
                "label": { "id": change.id, "name": change.label, "color": "#1d76db", "description": "" },
                "action": if change.added { "add" } else { "remove" },
            })
        })
        .collect();
    page_of_list(events, &query)
}
