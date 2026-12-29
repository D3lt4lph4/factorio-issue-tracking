use chrono::{DateTime, Utc};

/// A GitLab merge request linked to a work item, as it was when that work item was last read. One linked to several work
/// items is held by each.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeRequest {
    /// The GitLab global id.
    pub id: i64,
    pub iid: i64,
    /// The repository (GitLab project path) the merge request belongs to.
    pub repository: String,
    pub title: String,
    pub state: String,
    pub web_url: String,
    pub reviewers: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub merged_at: Option<DateTime<Utc>>,
}
