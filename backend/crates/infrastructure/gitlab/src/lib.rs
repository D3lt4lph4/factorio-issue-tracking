//! The GitLab REST API v4 client: issues changed since an instant, label events of an issue, merge requests related to an issue and the open epics of a group, mapped into domain types.
//! It must not contain database code or configuration parsing, and may depend on `factory-domain` and `factory-application` only (plus HTTP libraries).

mod changed_issues;
mod encoded_path;
mod error;
mod error_with_causes;
mod fetch_pages;
mod gitlab_client;
mod gitlab_reader;
mod label_changes;
mod open_epics;
mod references_json;
mod related_merge_requests;
mod send_request;
mod user_json;

pub use error::GitlabError;
pub use gitlab_client::GitlabClient;
