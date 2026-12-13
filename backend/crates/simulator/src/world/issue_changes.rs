use chrono::{DateTime, Utc};

use crate::world::simulated_issue::SimulatedIssue;
use crate::world::simulated_label_change::SimulatedLabelChange;
use crate::world::world_state::{FIRST_ISSUE_ID, World};

impl World {
    /// Adds an issue without labels and returns its id.
    pub fn create_issue(
        &mut self,
        project_path: &str,
        title: String,
        assignees: Vec<String>,
        at: DateTime<Utc>,
    ) -> i64 {
        let id = FIRST_ISSUE_ID + self.issues.len() as i64;
        let iid = self
            .issues
            .iter()
            .filter(|issue| issue.project_path == project_path)
            .count() as i64
            + 1;
        self.issues.push(SimulatedIssue {
            id,
            iid,
            project_path: project_path.to_string(),
            title,
            closed: false,
            labels: Vec::new(),
            assignees,
            feature: None,
            due_date: None,
            sprint: None,
            created_at: at,
            updated_at: at,
            closed_at: None,
        });
        id
    }

    /// Adds a label, with its label change; nothing happens when the issue already has it.
    pub fn add_label(&mut self, issue_id: i64, label: &str, at: DateTime<Utc>) {
        if self.issue(issue_id).labels.iter().any(|l| l == label) {
            return;
        }
        self.issue_mut(issue_id).labels.push(label.to_string());
        self.record_label_change(issue_id, label, true, at);
    }

    /// Removes a label, with its label change; nothing happens when the issue does not have it.
    pub fn remove_label(&mut self, issue_id: i64, label: &str, at: DateTime<Utc>) {
        let issue = self.issue_mut(issue_id);
        let Some(position) = issue.labels.iter().position(|l| l == label) else {
            return;
        };
        issue.labels.remove(position);
        self.record_label_change(issue_id, label, false, at);
    }

    pub fn close_issue(&mut self, issue_id: i64, at: DateTime<Utc>) {
        let issue = self.issue_mut(issue_id);
        issue.closed = true;
        issue.closed_at = Some(at);
        self.touch_issue(issue_id, at);
    }

    /// Marks the issue as changed at `at` (never earlier than its last change).
    pub fn touch_issue(&mut self, issue_id: i64, at: DateTime<Utc>) {
        let issue = self.issue_mut(issue_id);
        issue.updated_at = issue.updated_at.max(at);
    }

    fn record_label_change(&mut self, issue_id: i64, label: &str, added: bool, at: DateTime<Utc>) {
        self.label_changes.push(SimulatedLabelChange {
            id: self.label_changes.len() as i64 + 1,
            issue_id,
            label: label.to_string(),
            added,
            at,
        });
        self.touch_issue(issue_id, at);
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, hour, 0, 0).unwrap()
    }

    #[test]
    fn labels_are_recorded_once_and_bump_updated_at() {
        let mut world = World::new(1);
        let id = world.create_issue("g/p", "t".into(), vec![], at(8));
        world.add_label(id, "dev::doing", at(9));
        world.add_label(id, "dev::doing", at(10));
        assert_eq!(world.issue(id).labels, ["dev::doing"]);
        assert_eq!(world.label_changes.len(), 1);
        world.remove_label(id, "dev::doing", at(11));
        world.remove_label(id, "dev::doing", at(12));
        assert!(world.issue(id).labels.is_empty());
        assert_eq!(world.label_changes.len(), 2);
        assert!(!world.label_changes[1].added);
        assert_eq!(world.issue(id).updated_at, at(11));
    }

    #[test]
    fn iids_count_per_project_and_closing_stamps_the_issue() {
        let mut world = World::new(1);
        let a = world.create_issue("g/p", "a".into(), vec![], at(8));
        let b = world.create_issue("g/q", "b".into(), vec![], at(8));
        let c = world.create_issue("g/p", "c".into(), vec![], at(8));
        assert_eq!(
            (world.issue(a).iid, world.issue(b).iid, world.issue(c).iid),
            (1, 1, 2)
        );
        world.close_issue(c, at(9));
        assert!(world.issue(c).closed);
        assert_eq!(world.issue(c).closed_at, Some(at(9)));
        assert_eq!(world.issue(c).updated_at, at(9));
        assert!(world.issue_in_project("g/p", 2).is_some());
        assert!(world.issue_in_project("g/p", 3).is_none());
    }
}
