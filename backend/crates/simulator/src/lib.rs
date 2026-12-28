//! A stand-in for GitLab that simulates a project progressing: a world of issues, label events and merge requests built from the stored configuration of the back end or from `factory.yaml`, advanced by pure rules, and served on the GitLab REST v4 paths the `factory-gitlab` client reads.
//! It must not contain SQL, flow calculations or GitLab client code, writes nothing to the database, and may depend on `factory-domain`, `factory-floor-configuration-document`, `factory-host` and `factory-postgres` only (plus HTTP libraries).

pub mod configured_gitlab_layout;
pub mod gitlab_layout;
pub mod http_api;
pub mod rules;
pub mod simulator_settings;
pub mod world;

#[cfg(test)]
mod test_fixtures;
