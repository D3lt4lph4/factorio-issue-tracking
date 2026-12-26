use factory_domain::line::Line;
use std::ops::RangeInclusive;

use chrono::{DateTime, Utc};

use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::close_through_exit::{
    ExitTaken, close_through_exit, random_step_index_to_leave_from,
};
use crate::rules::random_feature_index::random_feature_index;
use crate::rules::starting_world::WorldBeingFilled;
use crate::rules::starting_world::journey::Journey;
use crate::world::days::days;

const ISSUE_COUNT_GONE_BY_EACH_EXIT: u32 = 4;
const FEATURE_CHANCE_PERCENT: usize = 75;
/// All closed within the last five weeks.
const LONGEST_DAYS_SINCE_LATEST_CLOSING: f64 = 34.0;
/// How long an issue stayed at its last step, as a share of the expected days of the step (1 for exactly as long).
const STAY_RATIO_AT_LAST_STEP: RangeInclusive<f64> = 0.3..=1.2;

/// An issue that left its last step in the past; it is still open and at that step.
struct PastIssue {
    issue_id: i64,
    left_last_step_at: DateTime<Utc>,
}

impl WorldBeingFilled<'_> {
    /// Adds issues that went through the whole line and closed: released on a line that ends, finished on a line that
    /// feeds another.
    pub fn add_finished_issues(&mut self, line_index: usize, issue_count: u32) {
        let last_step_index: usize = self.gitlab_layout.line_at(line_index).steps.len() - 1;
        for _ in 0..issue_count {
            let past_issue: PastIssue = self.add_past_issue(StepAddress {
                line_index,
                step_index: last_step_index,
            });
            self.world
                .close_issue(past_issue.issue_id, past_issue.left_last_step_at);
        }
    }

    /// Adds a few issues that left by each exit of the line.
    pub fn add_issues_gone_by_exits(&mut self, line_index: usize) {
        let line: &Line = self.gitlab_layout.line_at(line_index);
        for exit in &line.exits {
            for _ in 0..ISSUE_COUNT_GONE_BY_EACH_EXIT {
                let step_index: usize =
                    random_step_index_to_leave_from(&mut self.world.random, line);
                let past_issue: PastIssue = self.add_past_issue(StepAddress {
                    line_index,
                    step_index,
                });
                let exit_taken: ExitTaken<'_> = ExitTaken {
                    issue_id: past_issue.issue_id,
                    left_step: &line.steps[step_index],
                    exit,
                    left_at: past_issue.left_last_step_at,
                };
                close_through_exit(&mut self.world, &exit_taken);
            }
        }
    }

    fn add_past_issue(&mut self, last_step_address: StepAddress) -> PastIssue {
        let days_since_latest_closing: f64 =
            self.world.random.fraction() * LONGEST_DAYS_SINCE_LATEST_CLOSING;
        let left_last_step_at: DateTime<Utc> =
            self.history_window.latest_closing_at() - days(days_since_latest_closing);
        let expected_days: f64 = self.gitlab_layout.step_at(last_step_address).expected_days;
        let days_at_last_step: f64 =
            expected_days * self.world.random.decimal_number_in(STAY_RATIO_AT_LAST_STEP);
        let feature_index: Option<usize> =
            random_feature_index(&mut self.world, FEATURE_CHANCE_PERCENT);
        let issue_id: i64 = self.add_issue_of_journey(&Journey {
            line_index: last_step_address.line_index,
            last_step_index: Some(last_step_address.step_index),
            last_stop_entered_at: left_last_step_at - days(days_at_last_step),
            feature_index,
        });
        PastIssue {
            issue_id,
            left_last_step_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::gitlab_layout::GitlabLayout;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, FUNCTIONAL_LINE_INDEX, example_layout, example_world,
    };
    use crate::world::issue_position::{IssuePosition, position_of};

    #[test]
    fn a_line_without_exits_has_the_closed_issues_of_the_size() {
        let gitlab_layout: GitlabLayout = example_layout();
        let closed_issue_count: usize = example_world(&gitlab_layout)
            .issues
            .iter()
            .filter(|issue| {
                issue.is_closed()
                    && issue.project_path
                        == gitlab_layout.simulated_lines[DEVELOPMENT_LINE_INDEX].project_path
            })
            .count();
        assert_eq!(closed_issue_count, 25);
    }

    #[test]
    fn four_issues_have_left_by_an_exit() {
        let gitlab_layout: GitlabLayout = example_layout();
        let functional_exit_issue_position: IssuePosition = IssuePosition::InExit {
            line_index: FUNCTIONAL_LINE_INDEX,
            exit_index: 0,
        };
        let gone_issue_count: usize = example_world(&gitlab_layout)
            .issues
            .iter()
            .filter(|issue| {
                issue.is_closed()
                    && position_of(&gitlab_layout, issue) == functional_exit_issue_position
            })
            .count();
        assert_eq!(gone_issue_count, 4);
    }
}
