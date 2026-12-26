use chrono::{DateTime, Utc};
use factory_domain::line::Line;

use crate::gitlab_layout::GitlabLayout;
use crate::rules::create_issue_of_line::{NewIssueOfLine, create_issue_of_line};
use crate::world::World;

/// An issue that enters a line.
pub struct ArrivingIssue {
    pub line_index: usize,
    /// Index into the world's features.
    pub feature_index: Option<usize>,
    pub arrived_at: DateTime<Utc>,
}

/// Creates a new issue of a line, in its storage or, when it has none, at its first step.
pub fn place_new_issue(
    world: &mut World,
    gitlab_layout: &GitlabLayout,
    arriving_issue: &ArrivingIssue,
) {
    let &ArrivingIssue {
        line_index,
        feature_index,
        arrived_at,
    }: &ArrivingIssue = arriving_issue;
    let new_issue_of_line: NewIssueOfLine = NewIssueOfLine {
        line_index,
        feature_index,
        is_assigned: false,
        created_at: arrived_at,
    };
    let issue_id: i64 = create_issue_of_line(world, gitlab_layout, &new_issue_of_line);
    let line: &Line = gitlab_layout.line_at(line_index);
    match &line.storage {
        Some(storage) => world.put_in_storage(storage, issue_id, arrived_at),
        None => world.add_label(issue_id, &line.steps[0].label, arrived_at),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gitlab_layout::step_address::StepAddress;
    use crate::test_fixtures::{
        DEVELOPMENT_LINE_INDEX, FUNCTIONAL_LINE_INDEX, example_layout, example_now,
    };
    use crate::world::issue_position::{IssuePosition, position_of};

    fn position_of_issue_arriving_on(line_index: usize) -> IssuePosition {
        let gitlab_layout: GitlabLayout = example_layout();
        let mut world: World = World::new(1);
        let arriving_issue: ArrivingIssue = ArrivingIssue {
            line_index,
            feature_index: None,
            arrived_at: example_now(),
        };
        place_new_issue(&mut world, &gitlab_layout, &arriving_issue);
        position_of(&gitlab_layout, &world.issues[0])
    }

    #[test]
    fn a_new_issue_waits_in_the_storage_of_its_line() {
        assert_eq!(
            position_of_issue_arriving_on(DEVELOPMENT_LINE_INDEX),
            IssuePosition::InStorage {
                line_index: DEVELOPMENT_LINE_INDEX
            }
        );
    }

    #[test]
    fn on_a_line_without_a_storage_a_new_issue_is_at_the_first_step() {
        assert_eq!(
            position_of_issue_arriving_on(FUNCTIONAL_LINE_INDEX),
            IssuePosition::AtStep(StepAddress {
                line_index: FUNCTIONAL_LINE_INDEX,
                step_index: 0
            })
        );
    }
}
