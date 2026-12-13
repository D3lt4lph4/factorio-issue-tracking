use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::http_api::page_of_list::page_of_list;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/projects/{project}/issues/{iid}/related_merge_requests`: the merge requests related to the issue.
pub async fn related_merge_requests_of_issue(
    State(state): State<SimulatorState>,
    Path((project, iid)): Path<(String, i64)>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let world = state.world.lock().expect("the world lock is not poisoned");
    let Some(issue) = world.issue_in_project(&project, iid) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let merge_requests = world
        .merge_requests
        .iter()
        .filter(|merge_request| merge_request.issue_id == issue.id)
        .map(|merge_request| {
            json!({
                "id": merge_request.id,
                "iid": merge_request.iid,
                "project_id": 2,
                "title": merge_request.title,
                "state": if merge_request.merged { "merged" } else { "opened" },
                "created_at": merge_request.created_at,
                "updated_at": merge_request.updated_at,
                "merged_at": merge_request.merged_at,
                "source_branch": format!("change-{}", merge_request.iid),
                "target_branch": "main",
                "reviewers": merge_request.reviewers.iter().enumerate().map(|(index, username)| json!({
                    "id": index + 1, "username": username, "name": username, "state": "active",
                })).collect::<Vec<_>>(),
                "web_url": format!("https://gitlab.example.com/{}/-/merge_requests/{}", merge_request.repository, merge_request.iid),
                "references": {
                    "short": format!("!{}", merge_request.iid),
                    "relative": format!("!{}", merge_request.iid),
                    "full": format!("{}!{}", merge_request.repository, merge_request.iid),
                },
            })
        })
        .collect();
    page_of_list(merge_requests, &query)
}
