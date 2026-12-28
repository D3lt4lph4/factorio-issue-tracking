use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::computed::floor_plan::step_plan::StepPlan;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::merge_open_merge_requests::merge_open_merge_requests;
use crate::rules::open_merge_request::{NewMergeRequest, open_merge_request};
use crate::world::World;
use crate::world::random_username::random_username;

/// How often a merge request is opened on entering a step that requires one: not always, to show the warning.
const MERGE_REQUEST_CHANCE_PERCENT: usize = 88;
const REVIEWER_CHANCE_PERCENT: usize = 75;

/// An issue going from one step to another.
pub struct StepMove {
    pub issue_id: i64,
    pub from_step_address: StepAddress,
    pub to_step_address: StepAddress,
    pub moved_at: DateTime<Utc>,
}

/// Swaps the step labels, assigns the issue if nobody is, and keeps its merge requests in step with it: merged on
/// leaving a step that requires one, opened on entering such a step.
pub fn move_to_step(world: &mut World, gitlab_layout: &GitlabLayout, step_move: &StepMove) {
    let &StepMove {
        issue_id,
        from_step_address,
        to_step_address,
        moved_at,
    }: &StepMove = step_move;
    let left_step: &StepPlan = gitlab_layout.step_at(from_step_address);
    let entered_step: &StepPlan = gitlab_layout.step_at(to_step_address);
    world.remove_label(issue_id, &left_step.label, moved_at);
    world.add_label(issue_id, &entered_step.label, moved_at);
    if world.issue(issue_id).assignees.is_empty() {
        let assignee: String = random_username(&mut world.random);
        world.issue_mut(issue_id).assignees.push(assignee);
    }
    if left_step.requires.contains(&StepRequirement::MergeRequest) {
        merge_open_merge_requests(world, issue_id, moved_at);
    }
    if entered_step
        .requires
        .contains(&StepRequirement::MergeRequest)
    {
        open_merge_request_now_and_then(world, gitlab_layout, step_move);
    }
}

fn open_merge_request_now_and_then(
    world: &mut World,
    gitlab_layout: &GitlabLayout,
    step_move: &StepMove,
) {
    let has_merge_request: bool = world.random.chance(MERGE_REQUEST_CHANCE_PERCENT);
    if has_merge_request {
        let new_merge_request: NewMergeRequest = NewMergeRequest {
            issue_id: step_move.issue_id,
            has_reviewer: world.random.chance(REVIEWER_CHANCE_PERCENT),
            opened_at: step_move.moved_at,
        };
        open_merge_request(world, gitlab_layout, &new_merge_request);
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use std::ops::Range;

    use super::*;
    use crate::test_fixtures::{
        DOING_ADDRESS, REVIEW_ADDRESS, TEST_ADDRESS, empty_world, example_issue, example_layout,
        example_now,
    };
    use factory_domain::label::Label;

    const MOVED_ISSUE_COUNT: usize = 100;

    /// Issues moved from Doing to Review, an hour after they were created.
    fn world_moved_to_review() -> World {
        let mut world: World = empty_world();
        for _ in 0..MOVED_ISSUE_COUNT {
            let step_move: StepMove = StepMove {
                issue_id: example_issue()
                    .labelled(&["cat::dev", "dev::doing"])
                    .add_to(&mut world),
                from_step_address: DOING_ADDRESS,
                to_step_address: REVIEW_ADDRESS,
                moved_at: example_now() + Duration::hours(1),
            };
            move_to_step(&mut world, &example_layout(), &step_move);
        }
        world
    }

    #[test]
    fn a_moved_issue_carries_the_main_label_and_of_the_steps_the_entered_one_only() {
        assert_eq!(
            world_moved_to_review().issues[0].labels,
            [Label::from("cat::dev"), Label::from("dev::review")]
        );
    }

    #[test]
    fn a_moved_issue_that_nobody_had_is_assigned_to_one_person() {
        assert_eq!(world_moved_to_review().issues[0].assignees.len(), 1);
    }

    #[test]
    fn most_issues_entering_the_review_get_a_merge_request_but_not_all() {
        let merge_request_count: usize = world_moved_to_review().merge_requests.len();
        let most_but_not_all_merge_request_counts: Range<usize> =
            MOVED_ISSUE_COUNT * 3 / 4..MOVED_ISSUE_COUNT;
        assert!(
            most_but_not_all_merge_request_counts.contains(&merge_request_count),
            "{merge_request_count}"
        );
    }

    #[test]
    fn leaving_the_review_merges_the_merge_request() {
        let mut world: World = world_moved_to_review();
        let merged_at: DateTime<Utc> = example_now() + Duration::hours(2);
        let step_move: StepMove = StepMove {
            issue_id: world.merge_requests[0].issue_id,
            from_step_address: REVIEW_ADDRESS,
            to_step_address: TEST_ADDRESS,
            moved_at: merged_at,
        };
        move_to_step(&mut world, &example_layout(), &step_move);
        assert_eq!(world.merge_requests[0].merged_at, Some(merged_at));
    }
}
