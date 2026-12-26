//! The state of the simulated GitLab: issues, their label changes, merge requests and features, with the small operations that change them.

pub mod close_issue;
pub mod create_issue;
pub mod days;
pub mod feature;
pub mod issue;
pub mod issue_deadline;
pub mod issue_labels;
pub mod issue_position;
pub mod issue_title;
pub mod iteration_dates;
pub mod label_change;
pub mod merge_request;
pub mod random;
pub mod random_username;

use chrono::{DateTime, Utc};

use crate::world::feature::Feature;
use crate::world::issue::Issue;
use crate::world::label_change::LabelChange;
use crate::world::merge_request::MergeRequest;
use crate::world::random::Random;

const FIRST_ISSUE_ID: i64 = 1000;
const FIRST_TASK_NUMBER: u32 = 100;

/// Everything the simulated GitLab holds.
#[derive(Debug, Clone)]
pub struct World {
    /// An issue's position in this list is its id minus `FIRST_ISSUE_ID`.
    pub issues: Vec<Issue>,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
    pub features: Vec<Feature>,
    pub advance_count: u32,
    pub next_task_number: u32,
    pub random: Random,
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self {
            issues: Vec::new(),
            label_changes: Vec::new(),
            merge_requests: Vec::new(),
            features: Vec::new(),
            advance_count: 0,
            next_task_number: FIRST_TASK_NUMBER,
            random: Random::new(seed),
        }
    }

    pub fn issue(&self, issue_id: i64) -> &Issue {
        &self.issues[(issue_id - FIRST_ISSUE_ID) as usize]
    }

    pub fn issue_mut(&mut self, issue_id: i64) -> &mut Issue {
        &mut self.issues[(issue_id - FIRST_ISSUE_ID) as usize]
    }

    pub fn issue_in_project(&self, project_path: &str, issue_iid: i64) -> Option<&Issue> {
        self.issues
            .iter()
            .find(|issue: &&Issue| issue.project_path == project_path && issue.iid == issue_iid)
    }

    /// Marks the issue as changed at `changed_at` (never earlier than its last change).
    pub fn touch_issue(&mut self, issue_id: i64, changed_at: DateTime<Utc>) {
        let issue: &mut Issue = self.issue_mut(issue_id);
        issue.updated_at = issue.updated_at.max(changed_at);
    }
}
