use serde_json::{Value, json};

use crate::http_api::gitlab::web_address::WEB_ADDRESS;

/// The reviewers of a merge request.
pub fn reviewers_json(usernames: &[String]) -> Vec<Value> {
    usernames
        .iter()
        .enumerate()
        .map(|(user_index, username): (usize, &String)| user_json(user_index, username))
        .collect()
}

/// The assignees of an issue: shown like reviewers, with their address.
pub fn assignees_json(usernames: &[String]) -> Vec<Value> {
    usernames
        .iter()
        .enumerate()
        .map(|(user_index, username): (usize, &String)| {
            let mut assignee_json: serde_json::Value = user_json(user_index, username);
            assignee_json["web_url"] = json!(format!("{WEB_ADDRESS}/{username}"));
            assignee_json
        })
        .collect()
}

fn user_json(user_index: usize, username: &str) -> Value {
    json!({
        "id": user_index + 1,
        "username": username,
        "name": username,
        "state": "active",
    })
}
