//! The GitLab REST API v4 client: issues changed since an instant, label events of an issue, merge requests related to an issue and the open epics of a group, mapped into domain types.
//! It must not contain database code or configuration parsing, and may depend on `factory-domain` and `factory-application` only (plus HTTP libraries).

mod answers_json;
mod error;
mod gitlab_reader;
mod readings;
mod requests;

pub use error::GitlabError;
pub use requests::gitlab_client::GitlabClient;
