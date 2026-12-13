use crate::world::random::Random;
use crate::world::simulated_feature::SimulatedFeature;
use crate::world::simulated_issue::SimulatedIssue;
use crate::world::simulated_label_change::SimulatedLabelChange;
use crate::world::simulated_merge_request::SimulatedMergeRequest;

pub const FIRST_ISSUE_ID: i64 = 1000;
pub const FIRST_MERGE_REQUEST_ID: i64 = 3000;
pub const FIRST_FEATURE_ID: i64 = 5000;
pub const FIRST_TASK_NUMBER: u32 = 100;

/// Everything the simulated GitLab holds. Rules change it; no rule reads a clock, `now` is always a parameter.
#[derive(Debug, Clone)]
pub struct World {
    /// An issue's position in this list is its id minus `FIRST_ISSUE_ID`.
    pub issues: Vec<SimulatedIssue>,
    pub label_changes: Vec<SimulatedLabelChange>,
    pub merge_requests: Vec<SimulatedMergeRequest>,
    pub features: Vec<SimulatedFeature>,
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

    pub fn issue(&self, id: i64) -> &SimulatedIssue {
        &self.issues[(id - FIRST_ISSUE_ID) as usize]
    }

    pub fn issue_mut(&mut self, id: i64) -> &mut SimulatedIssue {
        &mut self.issues[(id - FIRST_ISSUE_ID) as usize]
    }

    pub fn issue_in_project(&self, project_path: &str, iid: i64) -> Option<&SimulatedIssue> {
        self.issues
            .iter()
            .find(|issue| issue.project_path == project_path && issue.iid == iid)
    }
}
