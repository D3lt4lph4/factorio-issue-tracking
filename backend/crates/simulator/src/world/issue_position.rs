use chrono::{DateTime, Utc};

use crate::world::simulated_issue::SimulatedIssue;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Where an issue is, judged from its labels the way the app judges it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssuePosition {
    Step { line: usize, step: usize },
    Storage { line: usize },
    Exit { line: usize, exit: usize },
    Nowhere,
}

/// An exit label wins, then a step label (the later step when there are two), then a storage label.
pub fn position_of(setup: &SimulatedSetup, issue: &SimulatedIssue) -> IssuePosition {
    let lines = &setup.factory.lines;
    for (line_index, line) in lines.iter().enumerate() {
        if let Some(exit) = line
            .exits
            .iter()
            .position(|exit| issue.labels.contains(&exit.label))
        {
            return IssuePosition::Exit {
                line: line_index,
                exit,
            };
        }
    }
    let mut step_found = None;
    for (line_index, line) in lines.iter().enumerate() {
        for (step_index, step) in line.steps.iter().enumerate() {
            if issue.labels.contains(&step.label) {
                step_found = Some(IssuePosition::Step {
                    line: line_index,
                    step: step_index,
                });
            }
        }
    }
    if let Some(position) = step_found {
        return position;
    }
    for (line_index, line) in lines.iter().enumerate() {
        if let Some(storage) = &line.storage
            && issue.labels.contains(&storage.label)
        {
            return IssuePosition::Storage { line: line_index };
        }
    }
    IssuePosition::Nowhere
}

impl World {
    /// When the issue last received `label`.
    pub fn label_added_at(&self, issue_id: i64, label: &str) -> DateTime<Utc> {
        self.label_changes
            .iter()
            .rev()
            .find(|change| change.issue_id == issue_id && change.added && change.label == label)
            .map_or(self.issue(issue_id).created_at, |change| change.at)
    }

    /// The open issues at a step, the one that has been there longest first.
    pub fn open_issue_ids_at_step(
        &self,
        setup: &SimulatedSetup,
        line: usize,
        step: usize,
    ) -> Vec<i64> {
        let label = &setup.factory.lines[line].steps[step].label;
        let mut found: Vec<(DateTime<Utc>, i64)> = self
            .issues
            .iter()
            .filter(|issue| {
                !issue.closed && position_of(setup, issue) == IssuePosition::Step { line, step }
            })
            .map(|issue| (self.label_added_at(issue.id, label), issue.id))
            .collect();
        found.sort();
        found.into_iter().map(|(_, id)| id).collect()
    }

    /// The open issues in the storage of a line, in no particular order.
    pub fn open_issue_ids_in_storage(&self, setup: &SimulatedSetup, line: usize) -> Vec<i64> {
        self.issues
            .iter()
            .filter(|issue| {
                !issue.closed && position_of(setup, issue) == IssuePosition::Storage { line }
            })
            .map(|issue| issue.id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::example_setup;

    fn issue_with(labels: &[&str]) -> SimulatedIssue {
        let mut world = World::new(1);
        let id = world.create_issue("g/p", "t".into(), vec![], Utc::now());
        let mut issue = world.issue(id).clone();
        issue.labels = labels.iter().map(|l| l.to_string()).collect();
        issue
    }

    #[test]
    fn exit_beats_step_beats_storage() {
        let setup = example_setup();
        assert_eq!(
            position_of(&setup, &issue_with(&["dev::backlog", "priority::1"])),
            IssuePosition::Storage { line: 3 }
        );
        assert_eq!(
            position_of(&setup, &issue_with(&["dev::backlog", "dev::doing"])),
            IssuePosition::Step { line: 3, step: 0 }
        );
        assert_eq!(
            position_of(&setup, &issue_with(&["dev::doing", "dev::review"])),
            IssuePosition::Step { line: 3, step: 1 }
        );
        assert_eq!(
            position_of(
                &setup,
                &issue_with(&["functional::draft", "functional::no-dev"])
            ),
            IssuePosition::Exit { line: 0, exit: 0 }
        );
        assert_eq!(
            position_of(&setup, &issue_with(&[])),
            IssuePosition::Nowhere
        );
    }
}
