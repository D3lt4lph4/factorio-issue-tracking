//! Runs one sync: reads changed issues, label events and merge requests from GitLab (behind `IssueSource`) and saves them (behind `SyncStore`), recording a sync run.
//! It must not contain HTTP routes, GitLab request details or SQL.

mod gitlab_issue_source;
mod issue_source;
mod run_sync;
mod sync_error;
mod sync_store;

#[cfg(test)]
mod test_fakes;

pub use gitlab_issue_source::GitlabIssueSource;
pub use issue_source::IssueSource;
pub use run_sync::{run_sync, sync_now};
pub use sync_error::SyncError;
pub use sync_store::SyncStore;
