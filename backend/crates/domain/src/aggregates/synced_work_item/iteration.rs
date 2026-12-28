use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// A GitLab iteration (time box) a work item is planned in; its end date stands in for a missing due date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Iteration {
    pub title: String,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
}
