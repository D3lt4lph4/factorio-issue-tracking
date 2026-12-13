use chrono::{DateTime, NaiveDate, Utc};

/// One issue of the simulated GitLab, with everything the issue endpoints show about it.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulatedIssue {
    /// The GitLab global id.
    pub id: i64,
    /// The id within its project.
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub closed: bool,
    pub labels: Vec<String>,
    pub assignees: Vec<String>,
    /// Index into the world's features.
    pub feature: Option<usize>,
    pub due_date: Option<NaiveDate>,
    /// The number of the two-week sprint the issue is in, see `issue_schedule`.
    pub sprint: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}
