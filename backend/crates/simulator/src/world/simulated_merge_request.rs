use chrono::{DateTime, Utc};

/// A merge request related to an issue; it is `opened` until merged.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulatedMergeRequest {
    pub id: i64,
    /// The id within its repository.
    pub iid: i64,
    pub repository: String,
    pub issue_id: i64,
    pub title: String,
    pub merged: bool,
    pub reviewers: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub merged_at: Option<DateTime<Utc>>,
}
