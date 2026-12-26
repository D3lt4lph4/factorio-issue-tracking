use crate::gitlab_layout::GitlabLayout;
use crate::world::issue::Issue;
use crate::world::issue_position::{IssuePosition, position_of};

/// Where every issue of the world is, the open ones apart from the closed ones.
pub(super) struct PositionsInWorld {
    open_issue_positions: Vec<IssuePosition>,
    closed_issue_positions: Vec<IssuePosition>,
}

impl PositionsInWorld {
    pub(super) fn of(
        gitlab_layout: &GitlabLayout,
        open_issues: &[&Issue],
        closed_issues: &[&Issue],
    ) -> Self {
        Self {
            open_issue_positions: positions_of(gitlab_layout, open_issues),
            closed_issue_positions: positions_of(gitlab_layout, closed_issues),
        }
    }

    pub(super) fn open_issue_count_at(&self, issue_position: IssuePosition) -> usize {
        count_equal(&self.open_issue_positions, issue_position)
    }

    /// Open and closed issues together.
    pub(super) fn issue_count_at(&self, issue_position: IssuePosition) -> usize {
        self.open_issue_count_at(issue_position)
            + count_equal(&self.closed_issue_positions, issue_position)
    }
}

fn positions_of(gitlab_layout: &GitlabLayout, issues: &[&Issue]) -> Vec<IssuePosition> {
    issues
        .iter()
        .map(|issue: &&Issue| position_of(gitlab_layout, issue))
        .collect()
}

fn count_equal(issue_positions: &[IssuePosition], issue_position: IssuePosition) -> usize {
    issue_positions
        .iter()
        .filter(|other_issue_position: &&IssuePosition| **other_issue_position == issue_position)
        .count()
}
