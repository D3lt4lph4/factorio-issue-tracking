use crate::world::issue::Issue;
use axum::extract::{Path, Query, State};
use axum::response::Response;

use crate::http_api::gitlab::issue_listing::{IssueListQuery, issue_listing};
use crate::http_api::gitlab::refusal::not_found;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/groups/{group}/issues`: the issues of the projects under the group.
pub async fn group_issues(
    State(simulator_state): State<SimulatorState>,
    Path(group_path): Path<String>,
    Query(issue_list_query): Query<IssueListQuery>,
) -> Response {
    if !simulator_state.gitlab_layout.knows_group(&group_path) {
        return not_found(&format!(
            "listing the issues of the group `{group_path}`: it is not in the configuration"
        ));
    }
    let path_prefix: String = format!("{group_path}/");
    issue_listing(&simulator_state, &issue_list_query, |issue: &Issue| {
        issue.project_path.starts_with(&path_prefix)
    })
}
