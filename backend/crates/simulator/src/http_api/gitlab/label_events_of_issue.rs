use crate::world::World;
use crate::world::issue::Issue;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use factory_domain::aggregates::synced_work_item::label_change::LabelAction;
use serde_json::{Value, json};
use std::sync::MutexGuard;

use crate::http_api::gitlab::page_of_list::{PageQuery, page_of_list};
use crate::http_api::gitlab::refusal::not_found;
use crate::http_api::simulator_state::SimulatorState;
use crate::world::label_change::LabelChange;

const LABEL_COLOUR: &str = "#1d76db";

/// `GET /api/v4/projects/{project}/issues/{iid}/resource_label_events`: every label added or removed on the issue, oldest first.
pub async fn label_events_of_issue(
    State(simulator_state): State<SimulatorState>,
    Path((project_path, issue_iid)): Path<(String, i64)>,
    Query(page_query): Query<PageQuery>,
) -> Response {
    let world: MutexGuard<'_, World> = simulator_state.locked_world();
    let Some(issue): Option<&Issue> = world.issue_in_project(&project_path, issue_iid) else {
        return not_found(&format!(
            "listing the label events of the issue {project_path}#{issue_iid}: there is no such issue"
        ));
    };
    let label_events_json: Vec<serde_json::Value> = world
        .label_changes
        .iter()
        .filter(|label_change: &&LabelChange| label_change.issue_id == issue.id)
        .map(label_event_json)
        .collect();
    page_of_list(label_events_json, &page_query)
}

fn label_event_json(label_change: &LabelChange) -> Value {
    let action_name: &str = match label_change.label_action {
        LabelAction::Added => "add",
        LabelAction::Removed => "remove",
    };
    json!({
        "id": label_change.id,
        "user": null,
        "created_at": label_change.changed_at,
        "resource_type": "Issue",
        "resource_id": label_change.issue_id,
        "label": {
            "id": label_change.id,
            "name": label_change.label.as_str(),
            "color": LABEL_COLOUR,
            "description": "",
        },
        "action": action_name,
    })
}
