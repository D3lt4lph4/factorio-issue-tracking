use crate::rules::starting_world::WorldBeingFilled;
use crate::world::issue::Issue;
use crate::world::issue_position::IssueAtStep;
use crate::world::issue_title::title_without_identifier;

const ISSUE_COUNT_WITHOUT_TASK_IDENTIFIER: usize = 4;

impl WorldBeingFilled<'_> {
    /// Takes the task identifier out of the title of a few issues at steps, to show the warning of the check. The same
    /// issue may be drawn twice; its title then loses its first word too.
    pub fn remove_some_task_identifiers(&mut self) {
        let issues_at_steps: Vec<IssueAtStep> = self.world.open_issues_at_steps(self.gitlab_layout);
        if self.gitlab_layout.task_identifier_shape.is_none() || issues_at_steps.is_empty() {
            return;
        }
        for _ in 0..ISSUE_COUNT_WITHOUT_TASK_IDENTIFIER {
            let issue_id: i64 = self.world.random.pick(&issues_at_steps).issue_id;
            let issue: &mut Issue = self.world.issue_mut(issue_id);
            issue.title = title_without_identifier(&issue.title);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_fixtures::{example_layout, example_world};
    use crate::world::issue::Issue;

    #[test]
    fn one_to_four_issues_lack_a_task_identifier_in_their_title() {
        let issue_count_without_identifier: usize = example_world(&example_layout())
            .issues
            .iter()
            .filter(|issue: &&Issue| !issue.title.starts_with("TASK-"))
            .count();
        assert!(
            (1..=4).contains(&issue_count_without_identifier),
            "{issue_count_without_identifier}"
        );
    }
}
