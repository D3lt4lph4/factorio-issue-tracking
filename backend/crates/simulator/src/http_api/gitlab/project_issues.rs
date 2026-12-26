use crate::world::issue::Issue;
use axum::extract::{Path, Query, State};
use axum::response::Response;

use crate::http_api::gitlab::issue_listing::{IssueListQuery, issue_listing};
use crate::http_api::gitlab::refusal::not_found;
use crate::http_api::simulator_state::SimulatorState;

/// `GET /api/v4/projects/{project}/issues`: the issues of one project.
pub async fn project_issues(
    State(simulator_state): State<SimulatorState>,
    Path(project_path): Path<String>,
    Query(issue_list_query): Query<IssueListQuery>,
) -> Response {
    if !simulator_state.gitlab_layout.knows_project(&project_path) {
        return not_found(&format!(
            "listing the issues of the project `{project_path}`: it is not in the configuration"
        ));
    }
    issue_listing(&simulator_state, &issue_list_query, |issue: &Issue| {
        issue.project_path == project_path
    })
}
