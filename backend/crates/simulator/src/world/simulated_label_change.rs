use chrono::{DateTime, Utc};

/// A label added to or removed from an issue, served as a resource label event.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulatedLabelChange {
    pub id: i64,
    pub issue_id: i64,
    pub label: String,
    pub added: bool,
    pub at: DateTime<Utc>,
}
