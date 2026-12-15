use axum::Router;
use axum::routing::{get, post};

use crate::http_api::advance_now::advance_now;
use crate::http_api::group_epics::group_epics;
use crate::http_api::group_issues::group_issues;
use crate::http_api::label_events_of_issue::label_events_of_issue;
use crate::http_api::project_issues::project_issues;
use crate::http_api::related_merge_requests_of_issue::related_merge_requests_of_issue;
use crate::http_api::simulator_state::SimulatorState;
use crate::http_api::simulator_summary::simulator_summary;

/// Every path the simulator answers. The `PRIVATE-TOKEN` header is accepted whatever it holds.
pub fn simulator_router(state: SimulatorState) -> Router {
    Router::new()
        .route("/api/v4/groups/{group}/issues", get(group_issues))
        .route("/api/v4/groups/{group}/epics", get(group_epics))
        .route("/api/v4/projects/{project}/issues", get(project_issues))
        .route(
            "/api/v4/projects/{project}/issues/{iid}/resource_label_events",
            get(label_events_of_issue),
        )
        .route(
            "/api/v4/projects/{project}/issues/{iid}/related_merge_requests",
            get(related_merge_requests_of_issue),
        )
        .route("/simulator", get(simulator_summary))
        .route("/simulator/advance", post(advance_now))
        .with_state(state)
}
