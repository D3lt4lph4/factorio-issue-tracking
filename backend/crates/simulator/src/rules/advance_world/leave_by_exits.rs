use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::close_through_exit::{
    ExitTaken, close_through_exit, random_step_index_to_leave_from,
};
use crate::world::World;

const EXIT_CHANCE_PERCENT: usize = 20;

/// Now and then the issue that came last to a step leaves its line by one of its exits.
pub fn leave_by_exits(world: &mut World, gitlab_layout: &GitlabLayout, now: DateTime<Utc>) {
    for (line_index, line) in gitlab_layout.lines().enumerate() {
        if line.exits.is_empty() {
            continue;
        }
        let one_issue_leaves: bool = world.random.chance(EXIT_CHANCE_PERCENT);
        if !one_issue_leaves {
            continue;
        }
        let step_address: StepAddress = StepAddress {
            line_index,
            step_index: random_step_index_to_leave_from(&mut world.random, line),
        };
        let issue_ids_at_step: Vec<i64> = world.open_issue_ids_at_step(gitlab_layout, step_address);
        let Some(&issue_id): Option<&i64> = issue_ids_at_step.last() else {
            continue;
        };
        let exit_taken: ExitTaken<'_> = ExitTaken {
            issue_id,
            left_step: gitlab_layout.step_at(step_address),
            exit: world.random.pick(&line.exits),
            left_at: now,
        };
        close_through_exit(world, &exit_taken);
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{example_layout, example_now, example_world};
    use crate::world::issue::Issue;
    use factory_domain::label::Label;

    /// Enough for issues to leave.
    const ADVANCE_COUNT: usize = 40;

    fn left_at() -> DateTime<Utc> {
        example_now() + Duration::hours(1)
    }

    fn issues_that_left() -> Vec<Issue> {
        let gitlab_layout: GitlabLayout = example_layout();
        let mut world: World = example_world(&gitlab_layout);
        for _ in 0..ADVANCE_COUNT {
            leave_by_exits(&mut world, &gitlab_layout, left_at());
        }
        world
            .issues
            .into_iter()
            .filter(|issue: &Issue| issue.updated_at == left_at())
            .collect()
    }

    #[test]
    fn some_issues_leave_after_enough_advances() {
        assert!(!issues_that_left().is_empty());
    }

    #[test]
    fn an_issue_that_left_carries_the_exit_label() {
        assert!(
            issues_that_left()
                .iter()
                .all(|issue: &Issue| issue.has_label(&Label::from("functional::no-dev")))
        );
    }

    #[test]
    fn an_issue_that_left_is_closed() {
        assert!(
            issues_that_left()
                .iter()
                .all(|issue: &Issue| issue.closed_at == Some(left_at()))
        );
    }
}
