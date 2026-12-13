use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::http_api::issue_listing::issue_listing;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/groups/{group}/issues`: the issues of the projects under the group.
pub async fn group_issues(
    State(state): State<SimulatorState>,
    Path(group): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if !state.setup.knows_group(&group) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let prefix = format!("{group}/");
    issue_listing(&state, &query, |issue| {
        issue.project_path.starts_with(&prefix)
    })
}
