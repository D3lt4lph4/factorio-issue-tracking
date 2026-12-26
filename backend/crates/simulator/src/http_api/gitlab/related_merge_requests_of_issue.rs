use crate::world::World;
use crate::world::issue::Issue;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use serde_json::{Value, json};
use std::sync::MutexGuard;

use crate::http_api::gitlab::made_up_ids::MADE_UP_REPOSITORY_ID;
use crate::http_api::gitlab::page_of_list::{PageQuery, page_of_list};
use crate::http_api::gitlab::refusal::not_found;
use crate::http_api::gitlab::user_json::reviewers_json;
use crate::http_api::gitlab::web_address::WEB_ADDRESS;
use crate::http_api::simulator_state::SimulatorState;
use crate::world::merge_request::MergeRequest;

/// `GET /api/v4/projects/{project}/issues/{iid}/related_merge_requests`: the merge requests related to the issue.
pub async fn related_merge_requests_of_issue(
    State(simulator_state): State<SimulatorState>,
    Path((project_path, issue_iid)): Path<(String, i64)>,
    Query(page_query): Query<PageQuery>,
) -> Response {
    let world: MutexGuard<'_, World> = simulator_state.locked_world();
    let Some(issue): Option<&Issue> = world.issue_in_project(&project_path, issue_iid) else {
        return not_found(&format!(
            "listing the merge requests of the issue {project_path}#{issue_iid}: there is no such issue"
        ));
    };
    let merge_requests_json: Vec<serde_json::Value> = world
        .merge_requests
        .iter()
        .filter(|merge_request: &&MergeRequest| merge_request.issue_id == issue.id)
        .map(merge_request_json)
        .collect();
    page_of_list(merge_requests_json, &page_query)
}

fn merge_request_json(merge_request: &MergeRequest) -> Value {
    let MergeRequest {
        iid,
        repository_path,
        ..
    }: &MergeRequest = merge_request;
    json!({
        "id": merge_request.id,
        "iid": iid,
        "project_id": MADE_UP_REPOSITORY_ID,
        "title": merge_request.title,
        "state": if merge_request.is_merged() { "merged" } else { "opened" },
        "created_at": merge_request.created_at,
        "updated_at": merge_request.updated_at,
        "merged_at": merge_request.merged_at,
        "source_branch": format!("change-{iid}"),
        "target_branch": "main",
        "reviewers": reviewers_json(&merge_request.reviewers),
        "web_url": format!("{WEB_ADDRESS}/{repository_path}/-/merge_requests/{iid}"),
        "references": {
            "short": format!("!{iid}"),
            "relative": format!("!{iid}"),
            "full": format!("{repository_path}!{iid}"),
        },
    })
}
