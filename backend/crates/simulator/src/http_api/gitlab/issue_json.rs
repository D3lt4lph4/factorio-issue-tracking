use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::label::Label;
use serde_json::{Value, json};

use crate::gitlab_layout::GitlabLayout;
use crate::http_api::gitlab::epic_json::epic_json_in_issue;
use crate::http_api::gitlab::iteration_json::iteration_json;
use crate::http_api::gitlab::made_up_ids::MADE_UP_PROJECT_ID;
use crate::http_api::gitlab::user_json::assignees_json;
use crate::http_api::gitlab::web_address::WEB_ADDRESS;
use crate::world::World;
use crate::world::issue::Issue;

/// An issue as the issue list endpoints show it (the fields the client reads, and the usual ones around them).
pub fn issue_json(world: &World, gitlab_layout: &GitlabLayout, issue: &Issue) -> Value {
    let label_names: Vec<&str> = issue
        .labels
        .iter()
        .map(|label: &Label| label.as_str())
        .collect();
    json!({
        "id": issue.id,
        "iid": issue.iid,
        "project_id": MADE_UP_PROJECT_ID,
        "title": issue.title,
        "description": "Made up by the simulator.",
        "state": if issue.is_closed() { "closed" } else { "opened" },
        "created_at": issue.created_at,
        "updated_at": issue.updated_at,
        "closed_at": issue.closed_at,
        "labels": label_names,
        "assignees": assignees_json(&issue.assignees),
        "web_url": format!("{WEB_ADDRESS}/{}/-/issues/{}", issue.project_path, issue.iid),
        "references": issue_references_json(issue),
        "due_date": issue.due_date,
        "start_date": null,
        "epic": epic_of_issue_json(world, gitlab_layout, issue),
        "iteration": issue.iteration_number.map(iteration_json),
    })
}

/// The epic of the issue; null when it has none, or when features are not epics.
fn epic_of_issue_json(world: &World, gitlab_layout: &GitlabLayout, issue: &Issue) -> Value {
    match (&gitlab_layout.feature_source, issue.feature_index) {
        (FeatureSourcePlan::Epic, Some(feature_index)) => {
            epic_json_in_issue(world, gitlab_layout, feature_index)
        }
        (FeatureSourcePlan::Epic, None)
        | (FeatureSourcePlan::LabelPrefix { .. } | FeatureSourcePlan::Parent, _) => Value::Null,
    }
}

fn issue_references_json(issue: &Issue) -> Value {
    let project_name: &str = issue
        .project_path
        .rsplit('/')
        .next()
        .expect("a split text has a last part");
    json!({
        "short": format!("#{}", issue.iid),
        "relative": format!("{project_name}#{}", issue.iid),
        "full": format!("{}#{}", issue.project_path, issue.iid),
    })
}
