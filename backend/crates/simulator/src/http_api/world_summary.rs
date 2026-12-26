use factory_domain::label::Label;
use factory_domain::line::Line;
use serde::Serialize;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::world::World;
use crate::world::issue::Issue;
use crate::world::issue_position::{IssuePosition, position_of};

/// How many issues sit where. Its JSON keys are fixed: scripts read them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorldSummary {
    pub advance_count: u32,
    #[serde(rename = "open_work_items")]
    pub open_issue_count: usize,
    #[serde(rename = "closed_work_items")]
    pub closed_issue_count: usize,
    #[serde(rename = "features")]
    pub feature_count: usize,
    #[serde(rename = "lines")]
    pub line_summaries: Vec<LineSummary>,
}

/// The issues of one line, by the label that says where they are.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LineSummary {
    pub key: String,
    /// The open issues in the storage; `None` when the line has no storage.
    #[serde(rename = "storage")]
    pub stored_label_count: Option<LabelCount>,
    /// The open issues at each step.
    #[serde(rename = "steps")]
    pub step_label_counts: Vec<LabelCount>,
    /// The issues that left by each exit, open or closed.
    #[serde(rename = "exits")]
    pub exit_label_counts: Vec<LabelCount>,
}

/// How many issues are where a label puts them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabelCount {
    pub label: Label,
    #[serde(rename = "work_items")]
    pub issue_count: usize,
}

impl WorldSummary {
    pub fn of(world: &World, gitlab_layout: &GitlabLayout) -> Self {
        let (closed_issues, open_issues): (Vec<&Issue>, Vec<&Issue>) =
            world.issues.iter().partition(|issue| issue.is_closed());
        let positions_in_world: PositionsInWorld = PositionsInWorld {
            open_issue_positions: positions_of(gitlab_layout, &open_issues),
            closed_issue_positions: positions_of(gitlab_layout, &closed_issues),
        };
        Self {
            advance_count: world.advance_count,
            open_issue_count: open_issues.len(),
            closed_issue_count: closed_issues.len(),
            feature_count: world.features.len(),
            line_summaries: (0..gitlab_layout.simulated_lines.len())
                .map(|line_index| positions_in_world.line_summary(gitlab_layout, line_index))
                .collect(),
        }
    }
}

fn positions_of(gitlab_layout: &GitlabLayout, issues: &[&Issue]) -> Vec<IssuePosition> {
    issues
        .iter()
        .map(|issue| position_of(gitlab_layout, issue))
        .collect()
}

/// Where every issue of the world is.
struct PositionsInWorld {
    open_issue_positions: Vec<IssuePosition>,
    closed_issue_positions: Vec<IssuePosition>,
}

impl PositionsInWorld {
    fn line_summary(&self, gitlab_layout: &GitlabLayout, line_index: usize) -> LineSummary {
        let line: &Line = gitlab_layout.line_at(line_index);
        LineSummary {
            key: line.key.clone(),
            stored_label_count: line.storage.as_ref().map(|storage| LabelCount {
                label: storage.label.clone(),
                issue_count: self.open_issue_count_at(IssuePosition::InStorage { line_index }),
            }),
            step_label_counts: line
                .steps
                .iter()
                .enumerate()
                .map(|(step_index, step)| LabelCount {
                    label: step.label.clone(),
                    issue_count: self.open_issue_count_at(IssuePosition::AtStep(StepAddress {
                        line_index,
                        step_index,
                    })),
                })
                .collect(),
            exit_label_counts: line
                .exits
                .iter()
                .enumerate()
                .map(|(exit_index, exit)| LabelCount {
                    label: exit.label.clone(),
                    issue_count: self.issue_count_at(IssuePosition::InExit {
                        line_index,
                        exit_index,
                    }),
                })
                .collect(),
        }
    }

    fn open_issue_count_at(&self, issue_position: IssuePosition) -> usize {
        count_equal(&self.open_issue_positions, issue_position)
    }

    fn issue_count_at(&self, issue_position: IssuePosition) -> usize {
        self.open_issue_count_at(issue_position)
            + count_equal(&self.closed_issue_positions, issue_position)
    }
}

fn count_equal(issue_positions: &[IssuePosition], issue_position: IssuePosition) -> usize {
    issue_positions
        .iter()
        .filter(|other_issue_position| **other_issue_position == issue_position)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT_LINE_INDEX, example_layout, example_world};

    fn example_summary() -> WorldSummary {
        let gitlab_layout: GitlabLayout = example_layout();
        WorldSummary::of(&example_world(&gitlab_layout), &gitlab_layout)
    }

    #[test]
    fn the_summary_has_every_line_of_the_configuration() {
        let line_keys: Vec<String> = example_summary()
            .line_summaries
            .into_iter()
            .map(|line_summary| line_summary.key)
            .collect();
        assert_eq!(
            line_keys,
            ["functional", "bugs", "technical", "development"]
        );
    }

    #[test]
    fn the_stored_issues_are_counted_under_the_label_of_the_storage() {
        let world_summary: WorldSummary = example_summary();
        let stored_label_count: &LabelCount = world_summary.line_summaries[DEVELOPMENT_LINE_INDEX]
            .stored_label_count
            .as_ref()
            .unwrap();
        assert_eq!(stored_label_count.label, Label::from("dev::backlog"));
        assert_eq!(stored_label_count.issue_count, 300);
    }

    #[test]
    fn every_open_issue_is_counted_in_one_storage_or_at_one_step() {
        let world_summary: WorldSummary = example_summary();
        let counted_issue_count: usize = world_summary
            .line_summaries
            .iter()
            .flat_map(|line_summary| {
                line_summary
                    .step_label_counts
                    .iter()
                    .chain(&line_summary.stored_label_count)
            })
            .map(|label_count| label_count.issue_count)
            .sum();
        assert_eq!(counted_issue_count, world_summary.open_issue_count);
    }

    #[test]
    fn every_issue_is_counted_as_open_or_closed() {
        let gitlab_layout: GitlabLayout = example_layout();
        let world: World = example_world(&gitlab_layout);
        let world_summary: WorldSummary = WorldSummary::of(&world, &gitlab_layout);
        assert_eq!(
            world_summary.open_issue_count + world_summary.closed_issue_count,
            world.issues.len()
        );
    }

    #[test]
    fn the_features_are_counted() {
        assert_eq!(example_summary().feature_count, 6);
    }
}
