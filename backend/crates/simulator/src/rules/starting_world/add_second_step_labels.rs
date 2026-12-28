use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::world::issue_position::IssueAtStep;
use chrono::DateTime;
use chrono::Duration;
use chrono::Utc;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::label::Label;

use crate::rules::starting_world::WorldBeingFilled;

const ISSUE_COUNT_WITH_TWO_STEP_LABELS: usize = 2;
const MINUTES_SINCE_SECOND_LABEL_ADDED: i64 = 30;

/// An open issue at a step that is not the last of its line.
struct IssueWithNextStep<'a> {
    issue_id: i64,
    next_step_label: &'a Label,
}

impl WorldBeingFilled<'_> {
    /// Gives a couple of issues the label of the next step beside their own, to show the warning.
    pub fn add_some_second_step_labels(&mut self) {
        let issues_with_next_step: Vec<IssueWithNextStep<'_>> = self.issues_with_next_step();
        if issues_with_next_step.is_empty() {
            return;
        }
        let label_added_at: DateTime<Utc> =
            self.history_window.ends_at - Duration::minutes(MINUTES_SINCE_SECOND_LABEL_ADDED);
        for _ in 0..ISSUE_COUNT_WITH_TWO_STEP_LABELS {
            let issue_with_next_step: &IssueWithNextStep<'_> =
                self.world.random.pick(&issues_with_next_step);
            self.world.add_label(
                issue_with_next_step.issue_id,
                issue_with_next_step.next_step_label,
                label_added_at,
            );
        }
    }
}

impl<'a> WorldBeingFilled<'a> {
    fn issues_with_next_step(&self) -> Vec<IssueWithNextStep<'a>> {
        let gitlab_layout: &GitlabLayout = self.gitlab_layout;
        self.world
            .open_issues_at_steps(gitlab_layout)
            .into_iter()
            .filter_map(|issue_at_step: IssueAtStep| {
                let step_address: StepAddress = issue_at_step.step_address;
                let steps: &Vec<StepPlan> = &gitlab_layout.line_at(step_address.line_index).steps;
                let next_step: &StepPlan = steps.get(step_address.step_index + 1)?;
                Some(IssueWithNextStep {
                    issue_id: issue_at_step.issue_id,
                    next_step_label: &next_step.label,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::gitlab_layout::GitlabLayout;
    use crate::test_fixtures::{example_layout, example_world};
    use crate::world::issue::Issue;
    use factory_domain::computed::floor_plan::line_plan::LinePlan;
    use factory_domain::computed::floor_plan::step_plan::StepPlan;

    fn step_label_count(gitlab_layout: &GitlabLayout, issue: &Issue) -> usize {
        gitlab_layout
            .lines()
            .flat_map(|line: &LinePlan| &line.steps)
            .filter(|step: &&StepPlan| issue.has_label(&step.label))
            .count()
    }

    #[test]
    fn one_or_two_open_issues_carry_two_step_labels() {
        let gitlab_layout: GitlabLayout = example_layout();
        let issue_count_with_two_step_labels: usize = example_world(&gitlab_layout)
            .issues
            .iter()
            .filter(|issue: &&Issue| {
                !issue.is_closed() && step_label_count(&gitlab_layout, issue) == 2
            })
            .count();
        assert!(
            (1..=2).contains(&issue_count_with_two_step_labels),
            "{issue_count_with_two_step_labels}"
        );
    }
}
