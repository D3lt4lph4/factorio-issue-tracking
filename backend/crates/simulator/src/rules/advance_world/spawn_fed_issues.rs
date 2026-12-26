use std::ops::RangeInclusive;

use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::rules::advance_world::place_new_issue::{ArrivingIssue, place_new_issue};
use crate::world::World;

const FED_ISSUE_COUNT: RangeInclusive<i64> = 1..=4;

/// An issue finished on a line that feeds another one.
pub struct FinishedIssue {
    pub issue_id: i64,
    pub fed_line_index: usize,
    pub finished_at: DateTime<Utc>,
}

/// Creates a few issues on the fed line, in the feature of the finished one.
pub fn spawn_fed_issues(
    world: &mut World,
    gitlab_layout: &GitlabLayout,
    finished_issue: &FinishedIssue,
) {
    let arriving_issue: ArrivingIssue = ArrivingIssue {
        line_index: finished_issue.fed_line_index,
        feature_index: world.issue(finished_issue.issue_id).feature_index,
        arrived_at: finished_issue.finished_at,
    };
    for _ in 0..world.random.whole_number_in(FED_ISSUE_COUNT) {
        place_new_issue(world, gitlab_layout, &arriving_issue);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, example_layout, example_now, example_world,
    };
    use crate::world::issue::Issue;

    /// The feature of the finished issue: one of those of the example world.
    const FEATURE_INDEX: usize = 2;

    #[test]
    fn the_issues_of_the_fed_line_are_in_the_feature_of_the_finished_one() {
        let gitlab_layout: GitlabLayout = example_layout();
        let mut world: World = example_world(&gitlab_layout);
        let issue_count_before: usize = world.issues.len();
        let issue_in_feature: &Issue = world
            .issues
            .iter()
            .find(|issue: &&Issue| issue.feature_index == Some(FEATURE_INDEX))
            .unwrap();
        let finished_issue: FinishedIssue = FinishedIssue {
            issue_id: issue_in_feature.id,
            fed_line_index: DEVELOPMENT_LINE_INDEX,
            finished_at: example_now(),
        };
        spawn_fed_issues(&mut world, &gitlab_layout, &finished_issue);
        let fed_issues: &[Issue] = &world.issues[issue_count_before..];
        assert!(!fed_issues.is_empty());
        assert!(
            fed_issues
                .iter()
                .all(|issue: &Issue| issue.feature_index == Some(FEATURE_INDEX))
        );
    }
}
