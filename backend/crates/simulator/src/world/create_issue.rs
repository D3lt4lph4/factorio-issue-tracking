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
            .filter(|issue| issue.project_path == new_issue.project_path)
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
    use crate::test_fixtures::{example_now, issue_created_at};

    #[test]
    fn issues_are_numbered_within_their_project() {
        let mut world: World = World::new(1);
        let issue_iids: [i64; 3] = ["g/p", "g/q", "g/p"].map(|project_path| {
            let issue_id: i64 = issue_created_at(example_now())
                .in_project(project_path)
                .add_to(&mut world);
            world.issue(issue_id).iid
        });
        assert_eq!(issue_iids, [1, 1, 2]);
    }

    #[test]
    fn an_issue_is_found_by_its_project_and_number() {
        let mut world: World = World::new(1);
        let issue_id: i64 = issue_created_at(example_now())
            .in_project("g/p")
            .add_to(&mut world);
        let found_issue: &Issue = world.issue_in_project("g/p", 1).unwrap();
        assert_eq!(found_issue.id, issue_id);
    }

    #[test]
    fn no_issue_is_found_under_a_number_not_given_yet() {
        let mut world: World = World::new(1);
        issue_created_at(example_now())
            .in_project("g/p")
            .add_to(&mut world);
        assert!(world.issue_in_project("g/p", 2).is_none());
    }
}
