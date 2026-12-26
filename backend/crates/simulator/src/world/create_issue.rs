use chrono::{DateTime, Utc};

use crate::world::issue::Issue;
use crate::world::{FIRST_ISSUE_ID, World};

/// What an issue is created with; it has no label yet.
pub struct NewIssue {
    pub project_path: String,
    pub title: String,
    pub assignees: Vec<String>,
    /// Index into the world's features.
    pub feature_index: Option<usize>,
    pub created_at: DateTime<Utc>,
}

impl World {
    /// Adds an open issue and returns its id.
    pub fn create_issue(&mut self, new_issue: NewIssue) -> i64 {
        let issue_id: i64 = FIRST_ISSUE_ID + self.issues.len() as i64;
        let issue_count_in_project: usize = self
            .issues
            .iter()
            .filter(|issue: &&Issue| issue.project_path == new_issue.project_path)
            .count();
        self.issues.push(Issue {
            id: issue_id,
            iid: issue_count_in_project as i64 + 1,
            project_path: new_issue.project_path,
            title: new_issue.title,
            labels: Vec::new(),
            assignees: new_issue.assignees,
            feature_index: new_issue.feature_index,
            due_date: None,
            iteration_number: None,
            created_at: new_issue.created_at,
            updated_at: new_issue.created_at,
            closed_at: None,
        });
        issue_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{empty_world, example_issue};

    #[test]
    fn issues_are_numbered_within_their_project() {
        let mut world: World = empty_world();
        let issue_iids: [i64; 3] =
            ["acme/app", "acme/site", "acme/app"].map(|project_path: &str| {
                let issue_id: i64 = example_issue().in_project(project_path).add_to(&mut world);
                world.issue(issue_id).iid
            });
        assert_eq!(issue_iids, [1, 1, 2]);
    }

    #[test]
    fn an_issue_is_found_by_its_project_and_number() {
        let mut world: World = empty_world();
        let issue_id: i64 = example_issue().in_project("acme/app").add_to(&mut world);
        let issue_iid: i64 = world.issue(issue_id).iid;
        let found_issue: &Issue = world.issue_in_project("acme/app", issue_iid).unwrap();
        assert_eq!(found_issue.id, issue_id);
    }

    #[test]
    fn no_issue_is_found_under_a_number_not_given_yet() {
        let mut world: World = empty_world();
        let issue_id: i64 = example_issue().in_project("acme/app").add_to(&mut world);
        let next_issue_iid: i64 = world.issue(issue_id).iid + 1;
        assert!(world.issue_in_project("acme/app", next_issue_iid).is_none());
    }
}
