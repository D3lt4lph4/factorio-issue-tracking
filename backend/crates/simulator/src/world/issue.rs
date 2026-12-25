use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::label::Label;

/// One issue of the simulated GitLab, with everything the issue endpoints show about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    /// The GitLab global id.
    pub id: i64,
    /// The id within its project.
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub labels: Vec<Label>,
    pub assignees: Vec<String>,
    /// Index into the world's features.
    pub feature_index: Option<usize>,
    pub due_date: Option<NaiveDate>,
    /// The number of the two-week iteration the issue is in.
    pub iteration_number: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

impl Issue {
    pub fn is_closed(&self) -> bool {
        self.closed_at.is_some()
    }

    pub fn has_label(&self, label: &Label) -> bool {
        self.labels.contains(label)
    }
}
