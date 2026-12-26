use serde::Deserialize;

/// A GitLab user, as an assignee of an issue or a reviewer of a merge request.
#[derive(Debug, Deserialize)]
pub(crate) struct UserJson {
    username: String,
}

pub(crate) fn usernames(users_json: Vec<UserJson>) -> Vec<String> {
    users_json
        .into_iter()
        .map(|user_json: UserJson| user_json.username)
        .collect()
}
