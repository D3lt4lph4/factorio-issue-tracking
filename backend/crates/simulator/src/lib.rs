//! A stand-in for GitLab that simulates a project progressing: a world of issues, label events and merge requests built from `factory.yaml`, advanced by pure rules, and served on the GitLab REST v4 paths the `factory-gitlab` client reads.
//! It must not contain database code, flow calculations or GitLab client code, and may depend on `factory-domain` and `factory-config` only (plus HTTP libraries).

pub mod gitlab_layout;
pub mod http_api;
pub mod rules;
pub mod simulator_settings;
pub mod world;

#[cfg(test)]
mod test_fixtures;
