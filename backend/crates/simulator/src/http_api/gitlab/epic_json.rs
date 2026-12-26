use crate::world::feature::Feature;
use serde_json::{Value, json};

use crate::gitlab_layout::GitlabLayout;
use crate::http_api::gitlab::made_up_ids::MADE_UP_GROUP_ID;
use crate::http_api::gitlab::web_address::WEB_ADDRESS;
use crate::world::World;

/// A feature as the list of epics shows it.
pub fn listed_epic_json(
    world: &World,
    gitlab_layout: &GitlabLayout,
    feature_index: usize,
) -> Value {
    let mut epic_json: serde_json::Value = epic_json(world, feature_index);
    epic_json["state"] = json!("opened");
    epic_json["web_url"] = json!(epic_address(gitlab_layout, feature_index));
    epic_json
}

/// A feature as the epic of an issue; GitLab calls the address `url` there.
pub fn epic_json_in_issue(
    world: &World,
    gitlab_layout: &GitlabLayout,
    feature_index: usize,
) -> Value {
    let mut epic_json: serde_json::Value = epic_json(world, feature_index);
    epic_json["url"] = json!(epic_address(gitlab_layout, feature_index));
    epic_json
}

/// What both show.
fn epic_json(world: &World, feature_index: usize) -> Value {
    let feature: &Feature = &world.features[feature_index];
    json!({
        "id": feature.id,
        "iid": epic_iid(feature_index),
        "group_id": MADE_UP_GROUP_ID,
        "title": feature.title,
    })
}

/// The address of the epic, under the first configured group.
fn epic_address(gitlab_layout: &GitlabLayout, feature_index: usize) -> String {
    let group_path: &str = gitlab_layout
        .group_paths
        .first()
        .map_or("group", String::as_str);
    let epic_iid: usize = epic_iid(feature_index);
    format!("{WEB_ADDRESS}/groups/{group_path}/-/epics/{epic_iid}")
}

/// The number of the epic within its group.
fn epic_iid(feature_index: usize) -> usize {
    feature_index + 1
}
