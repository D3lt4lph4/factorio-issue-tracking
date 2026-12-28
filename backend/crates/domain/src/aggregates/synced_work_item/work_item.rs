use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::aggregates::synced_work_item::iteration::Iteration;
use crate::label::Label;

/// A GitLab issue, task or similar item, as last synced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkItem {
    /// The GitLab global id.
    pub id: i64,
    /// The id within its project.
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    /// The description text, searched by the checks together with the title.
    pub description: Option<String>,
    /// `opened` or `closed`.
    pub state: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    pub iteration: Option<Iteration>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    /// All labels the work item has now.
    pub labels: Vec<Label>,
    /// The item was created from an e-mail a client sent to the support address, not written by the team.
    #[serde(default)]
    pub created_by_email: bool,
}
