use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::advance_world::move_chance_percent::move_chance_percent;
use crate::rules::advance_world::spawn_fed_issues::{FinishedIssue, spawn_fed_issues};
use crate::rules::advance_world::worked_issue_ids::worked_issue_ids;
use crate::world::World;

/// Issues worked on at the last step of a line are finished now and then: they close. On a line that feeds another line
/// this spawns issues for the fed line; on a line that ends, the closed issue is released.
pub fn finish_last_steps(world: &mut World, gitlab_layout: &GitlabLayout, now: DateTime<Utc>) {
    for (line_index, line) in gitlab_layout.lines().enumerate() {
        let last_step_address: StepAddress = StepAddress {
            line_index,
            step_index: line.steps.len() - 1,
        };
        let finish_chance_percent: usize =
            move_chance_percent(gitlab_layout.step_at(last_step_address));
        let fed_line_index: Option<usize> =
            gitlab_layout.simulated_lines[line_index].fed_line_index;
        for issue_id in worked_issue_ids(world, gitlab_layout, last_step_address) {
            let is_finished: bool = world.random.chance(finish_chance_percent);
            if is_finished {
                world.close_issue(issue_id, now);
                if let Some(fed_line_index) = fed_line_index {
                    let finished_issue: FinishedIssue = FinishedIssue {
                        issue_id,
                        fed_line_index,
                        finished_at: now,
                    };
                    spawn_fed_issues(world, gitlab_layout, &finished_issue);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, example_layout, example_now, example_world,
    };
    use crate::world::issue::Issue;

    /// Enough for issues to be finished on every line.
    const FINISH_COUNT: usize = 10;

    /// The example world after its last steps were finished `FINISH_COUNT` times.
    struct FinishedSteps {
        world: World,
        issue_count_before: usize,
    }

    impl FinishedSteps {
        fn on_every_line() -> Self {
            let gitlab_layout: GitlabLayout = example_layout();
            let mut world: World = example_world(&gitlab_layout);
            let issue_count_before: usize = world.issues.len();
            for _ in 0..FINISH_COUNT {
                finish_last_steps(&mut world, &gitlab_layout, finished_at());
            }
            Self {
                world,
                issue_count_before,
            }
        }

        fn issues_finished_in(&self, project_path: &str) -> Vec<&Issue> {
            self.world
                .issues
                .iter()
                .filter(|issue: &&Issue| {
                    issue.closed_at == Some(finished_at()) && issue.project_path == project_path
                })
                .collect()
        }

        fn new_issues(&self) -> &[Issue] {
            &self.world.issues[self.issue_count_before..]
        }
    }

    fn finished_at() -> DateTime<Utc> {
        example_now() + Duration::days(1)
    }

    #[test]
    fn some_issues_at_the_last_step_of_a_feeding_line_close() {
        let finished_steps: FinishedSteps = FinishedSteps::on_every_line();
        assert!(
            !finished_steps
                .issues_finished_in("example-group/functional")
                .is_empty()
        );
    }

    #[test]
    fn some_issues_at_the_last_step_of_the_ending_line_close() {
        let finished_steps: FinishedSteps = FinishedSteps::on_every_line();
        assert!(
            !finished_steps
                .issues_finished_in("example-group/development")
                .is_empty()
        );
    }

    #[test]
    fn the_finished_issues_of_feeding_lines_fill_the_storage_of_the_fed_line() {
        let finished_steps: FinishedSteps = FinishedSteps::on_every_line();
        let stored_issue_ids: Vec<i64> = finished_steps
            .world
            .open_issue_ids_in_storage(&example_layout(), DEVELOPMENT_LINE_INDEX);
        assert!(!finished_steps.new_issues().is_empty());
        assert!(
            finished_steps
                .new_issues()
                .iter()
                .all(|issue: &Issue| stored_issue_ids.contains(&issue.id))
        );
    }
}
