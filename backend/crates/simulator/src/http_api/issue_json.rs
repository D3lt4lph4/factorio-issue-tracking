use factory_domain::feature_source::FeatureSource;
use serde_json::{Value, json};

use crate::world::issue_schedule::sprint_dates;
use crate::world::simulated_issue::SimulatedIssue;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

const WEB_ADDRESS: &str = "https://gitlab.example.com";

/// The address of the epic of the feature at `index`, under the first configured group.
pub fn epic_address(setup: &SimulatedSetup, index: usize) -> String {
    let group = setup
        .factory
        .gitlab
        .groups
        .first()
        .map_or("group", String::as_str);
    format!("{WEB_ADDRESS}/groups/{group}/-/epics/{}", index + 1)
}

/// An issue as the issue list endpoints show it (the fields the client reads, and the usual ones around them).
pub fn issue_json(world: &World, setup: &SimulatedSetup, issue: &SimulatedIssue) -> Value {
    let epic = match (&setup.factory.feature_source, issue.feature) {
        (FeatureSource::Epic, Some(index)) => {
            let feature = &world.features[index];
            json!({
                "id": feature.id,
                "iid": index + 1,
                "title": feature.title,
                "url": epic_address(setup, index),
                "group_id": 1,
            })
        }
        _ => Value::Null,
    };
    let name = issue.project_path.rsplit('/').next().unwrap_or("");
    json!({
        "id": issue.id,
        "iid": issue.iid,
        "project_id": 1,
        "title": issue.title,
        "description": "Made up by the simulator.",
        "state": if issue.closed { "closed" } else { "opened" },
        "created_at": issue.created_at,
        "updated_at": issue.updated_at,
        "closed_at": issue.closed_at,
        "labels": issue.labels,
        "assignees": issue.assignees.iter().enumerate().map(|(index, username)| json!({
            "id": index + 1, "username": username, "name": username, "state": "active",
            "web_url": format!("{WEB_ADDRESS}/{username}"),
        })).collect::<Vec<_>>(),
        "web_url": format!("{WEB_ADDRESS}/{}/-/issues/{}", issue.project_path, issue.iid),
        "references": {
            "short": format!("#{}", issue.iid),
            "relative": format!("{name}#{}", issue.iid),
            "full": format!("{}#{}", issue.project_path, issue.iid),
        },
        "due_date": issue.due_date,
        "start_date": null,
        "epic": epic,
        "iteration": issue.sprint.map(|number| {
            let (start, due) = sprint_dates(number);
            json!({
                "id": number + 1, "iid": number + 1, "sequence": number + 1, "group_id": 1,
                "title": format!("Sprint {number}"), "state": 2,
                "start_date": start, "due_date": due,
                "web_url": format!("{WEB_ADDRESS}/groups/iterations/{}", number + 1),
            })
        }),
    })
}
