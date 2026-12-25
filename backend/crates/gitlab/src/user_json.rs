use serde::Deserialize;

/// A GitLab user, as an assignee of an issue or a reviewer of a merge request.
#[derive(Debug, Deserialize)]
pub(crate) struct UserJson {
    username: String,
}

pub(crate) fn usernames(users: Vec<UserJson>) -> Vec<String> {
    users.into_iter().map(|user| user.username).collect()
}
