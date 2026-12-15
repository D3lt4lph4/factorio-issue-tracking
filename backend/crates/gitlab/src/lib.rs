//! The GitLab REST API v4 client: issues changed since an instant, label events of an issue, merge requests related to an issue and the open epics of a group, mapped into domain types.
//! It must not contain database code or configuration parsing, and may depend on `factory-domain` only (plus HTTP libraries).

mod changed_issues;
mod error;
mod feature_of_issue;
mod fetch_pages;
mod gitlab_client;
mod issue;
mod label_events;
mod open_epics;
mod related_merge_requests;
mod send_request;

pub use error::GitlabError;
pub use gitlab_client::GitlabClient;
pub use issue::Issue;
