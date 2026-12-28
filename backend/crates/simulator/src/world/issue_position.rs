use chrono::{DateTime, Utc};
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;
use factory_domain::label::Label;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::world::World;
use crate::world::issue::Issue;

/// Where an issue is, judged from its labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssuePosition {
    AtStep(StepAddress),
    InStorage {
        line_index: usize,
    },
    InExit {
        line_index: usize,
        exit_index: usize,
    },
    OffFloor,
}

/// Only on the lines whose main label the issue carries. An exit label wins, then a step label (the later step when there
/// are two), then a storage label.
pub fn position_of(gitlab_layout: &GitlabLayout, issue: &Issue) -> IssuePosition {
    exit_position_of(gitlab_layout, issue)
        .or_else(|| step_position_of(gitlab_layout, issue))
        .or_else(|| storage_position_of(gitlab_layout, issue))
        .unwrap_or(IssuePosition::OffFloor)
}

fn lines_of_main_label<'a>(
    gitlab_layout: &'a GitlabLayout,
    issue: &'a Issue,
) -> impl DoubleEndedIterator<Item = (usize, &'a LinePlan)> {
    gitlab_layout
        .lines()
        .enumerate()
        .filter(|(_, line): &(usize, &LinePlan)| issue.has_label(&line.main_label))
}

fn exit_position_of(gitlab_layout: &GitlabLayout, issue: &Issue) -> Option<IssuePosition> {
    lines_of_main_label(gitlab_layout, issue).find_map(|(line_index, line): (usize, &LinePlan)| {
        let exit_index: usize = line
            .exits
            .iter()
            .position(|exit: &ExitPlan| issue.has_label(&exit.label))?;
        Some(IssuePosition::InExit {
            line_index,
            exit_index,
        })
    })
}

fn step_position_of(gitlab_layout: &GitlabLayout, issue: &Issue) -> Option<IssuePosition> {
    let mut lines_from_the_last = lines_of_main_label(gitlab_layout, issue).rev();
    lines_from_the_last.find_map(|(line_index, line): (usize, &LinePlan)| {
        let step_index: usize = line
            .steps
            .iter()
            .rposition(|step: &StepPlan| issue.has_label(&step.label))?;
        Some(IssuePosition::AtStep(StepAddress {
            line_index,
            step_index,
        }))
    })
}

fn storage_position_of(gitlab_layout: &GitlabLayout, issue: &Issue) -> Option<IssuePosition> {
    let (line_index, _): (usize, &LinePlan) =
        lines_of_main_label(gitlab_layout, issue).find(|(_, line): &(usize, &LinePlan)| {
            line.storage
                .as_ref()
                .is_some_and(|storage: &StoragePlan| issue.has_label(&storage.label))
        })?;
    Some(IssuePosition::InStorage { line_index })
}

/// An open issue with the step it is at.
#[derive(Debug, Clone, Copy)]
pub struct IssueAtStep {
    pub issue_id: i64,
    pub step_address: StepAddress,
}

impl World {
    /// The open issues at a step, the one that has been there longest first.
    pub fn open_issue_ids_at_step(
        &self,
        gitlab_layout: &GitlabLayout,
        step_address: StepAddress,
    ) -> Vec<i64> {
        let step_label: &Label = &gitlab_layout.step_at(step_address).label;
        let mut issue_ids: Vec<i64> =
            self.open_issue_ids_at(gitlab_layout, IssuePosition::AtStep(step_address));
        issue_ids
            .sort_by_key(|&issue_id: &i64| (self.label_added_at(issue_id, step_label), issue_id));
        issue_ids
    }

    /// The open issues in the storage of a line, in the order they were created.
    pub fn open_issue_ids_in_storage(
        &self,
        gitlab_layout: &GitlabLayout,
        line_index: usize,
    ) -> Vec<i64> {
        self.open_issue_ids_at(gitlab_layout, IssuePosition::InStorage { line_index })
    }

    /// The open issues at any step, in the order they were created.
    pub fn open_issues_at_steps(&self, gitlab_layout: &GitlabLayout) -> Vec<IssueAtStep> {
        self.open_issues()
            .filter_map(|issue: &Issue| match position_of(gitlab_layout, issue) {
                IssuePosition::AtStep(step_address) => Some(IssueAtStep {
                    issue_id: issue.id,
                    step_address,
                }),
                _ => None,
            })
            .collect()
    }

    fn open_issue_ids_at(
        &self,
        gitlab_layout: &GitlabLayout,
        issue_position: IssuePosition,
    ) -> Vec<i64> {
        self.open_issues()
            .filter(|issue: &&Issue| position_of(gitlab_layout, issue) == issue_position)
            .map(|issue: &Issue| issue.id)
            .collect()
    }

    fn open_issues(&self) -> impl Iterator<Item = &Issue> {
        self.issues
            .iter()
            .filter(|issue: &&Issue| !issue.is_closed())
    }

    /// When the issue entered the step it is or was at.
    pub fn entered_step_at(
        &self,
        gitlab_layout: &GitlabLayout,
        issue_at_step: IssueAtStep,
    ) -> DateTime<Utc> {
        let IssueAtStep {
            issue_id,
            step_address,
        }: IssueAtStep = issue_at_step;
        self.label_added_at(issue_id, &gitlab_layout.step_at(step_address).label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, DOING_ADDRESS, NO_DEVELOPMENT_EXIT_POSITION, REVIEW_ADDRESS,
        empty_world, example_issue, example_layout,
    };

    fn position_with_labels(labels: &[&str]) -> IssuePosition {
        let mut world: World = empty_world();
        let issue_id: i64 = example_issue().labelled(labels).add_to(&mut world);
        position_of(&example_layout(), world.issue(issue_id))
    }

    #[test]
    fn an_issue_with_a_storage_label_is_in_the_storage() {
        assert_eq!(
            position_with_labels(&["cat::dev", "dev::backlog"]),
            IssuePosition::InStorage {
                line_index: DEVELOPMENT_LINE_INDEX
            }
        );
    }

    #[test]
    fn a_step_label_wins_over_a_storage_label() {
        assert_eq!(
            position_with_labels(&["cat::dev", "dev::backlog", "dev::doing"]),
            IssuePosition::AtStep(DOING_ADDRESS)
        );
    }

    #[test]
    fn of_two_step_labels_the_later_step_wins() {
        assert_eq!(
            position_with_labels(&["cat::dev", "dev::review", "dev::doing"]),
            IssuePosition::AtStep(REVIEW_ADDRESS)
        );
    }

    #[test]
    fn an_exit_label_wins_over_a_step_label() {
        assert_eq!(
            position_with_labels(&["cat::functional", "functional::draft", "functional::no-dev"]),
            NO_DEVELOPMENT_EXIT_POSITION
        );
    }

    #[test]
    fn an_issue_without_a_label_of_the_lines_is_off_the_floor() {
        assert_eq!(position_with_labels(&["other"]), IssuePosition::OffFloor);
    }

    #[test]
    fn a_step_label_without_the_main_label_of_its_line_is_off_the_floor() {
        assert_eq!(
            position_with_labels(&["dev::doing"]),
            IssuePosition::OffFloor
        );
    }
}
