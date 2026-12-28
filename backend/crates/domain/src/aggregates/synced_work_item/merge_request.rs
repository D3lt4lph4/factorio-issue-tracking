use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A GitLab merge request linked to a work item, as last synced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeRequest {
    /// The GitLab global id.
    pub id: i64,
    pub iid: i64,
    /// The repository (GitLab project path) the merge request belongs to.
    pub repository: String,
    pub work_item_id: Option<i64>,
    pub title: String,
    pub state: String,
    pub web_url: String,
    pub reviewers: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub merged_at: Option<DateTime<Utc>>,
}
