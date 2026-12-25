use chrono::{DateTime, Utc};

/// A merge request related to an issue; it is open until merged.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeRequest {
    pub id: i64,
    /// The id within its repository.
    pub iid: i64,
    pub repository_path: String,
    pub issue_id: i64,
    pub title: String,
    pub reviewers: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub merged_at: Option<DateTime<Utc>>,
}

impl MergeRequest {
    pub fn is_merged(&self) -> bool {
        self.merged_at.is_some()
    }
}
