use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::http_api::issue_listing::issue_listing;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/projects/{project}/issues`: the issues of one project.
pub async fn project_issues(
    State(state): State<SimulatorState>,
    Path(project): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if !state.setup.knows_project(&project) {
        return StatusCode::NOT_FOUND.into_response();
    }
    issue_listing(&state, &query, |issue| issue.project_path == project)
}
