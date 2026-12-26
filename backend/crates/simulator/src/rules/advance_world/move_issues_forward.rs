use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::advance_world::move_chance_percent::move_chance_percent;
use crate::rules::advance_world::move_to_step::{StepMove, move_to_step};
use crate::rules::advance_world::worked_issue_ids::worked_issue_ids;
use crate::world::World;

/// How many issues may wait on the belt before a station: a step takes issues while it holds fewer than its places plus this.
const MAXIMUM_ISSUE_COUNT_ON_BELT: usize = 3;

/// Issues worked on at a step move on to the next one now and then, as long as the next step has room.
/// Steps are handled from the last to the first so that places freed ahead are used.
pub fn move_issues_forward(world: &mut World, gitlab_layout: &GitlabLayout, now: DateTime<Utc>) {
    for (line_index, line) in gitlab_layout.lines().enumerate() {
        for step_index in (0..line.steps.len() - 1).rev() {
            let from_step_address: StepAddress = StepAddress {
                line_index,
                step_index,
            };
            let to_step_address: StepAddress = StepAddress {
                line_index,
                step_index: step_index + 1,
            };
            let move_chance_percent: usize = move_chance_percent(&line.steps[step_index]);
            let maximum_issue_count_at_next_step: usize =
                line.steps[step_index + 1].place_count as usize + MAXIMUM_ISSUE_COUNT_ON_BELT;
            let mut issue_count_at_next_step: usize = world
                .open_issue_ids_at_step(gitlab_layout, to_step_address)
                .len();
            for issue_id in worked_issue_ids(world, gitlab_layout, from_step_address) {
                if issue_count_at_next_step >= maximum_issue_count_at_next_step {
                    break;
                }
                let moves_on: bool = world.random.chance(move_chance_percent);
                if moves_on {
                    let step_move: StepMove = StepMove {
                        issue_id,
                        from_step_address,
                        to_step_address,
                        moved_at: now,
                    };
                    move_to_step(world, gitlab_layout, &step_move);
                    issue_count_at_next_step += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use std::ops::Range;

    use super::*;
    use crate::test_fixtures::{
        DOING_ADDRESS, REVIEW_ADDRESS, empty_world, example_issue, example_layout, example_now,
    };
    use crate::world::issue_position::{IssuePosition, position_of};

    /// More than all the steps after Doing can take.
    const ISSUE_COUNT_AT_DOING: usize = 40;
    /// Enough for every step to fill up.
    const MOVE_COUNT: usize = 100;
    const SEEDS: Range<u64> = 0..10;

    fn moved_at() -> DateTime<Utc> {
        example_now() + Duration::hours(1)
    }

    /// How many issues Review holds once many issues at Doing were moved forward many times. Nothing leaves the last
    /// step here, so every step after the first fills up.
    fn issue_count_in_full_review(seed: u64) -> usize {
        let gitlab_layout: GitlabLayout = example_layout();
        let mut world: World = World::new(seed);
        for _ in 0..ISSUE_COUNT_AT_DOING {
            example_issue()
                .labelled(&["cat::dev", "dev::doing"])
                .add_to(&mut world);
        }
        for _ in 0..MOVE_COUNT {
            move_issues_forward(&mut world, &gitlab_layout, moved_at());
        }
        world
            .open_issue_ids_at_step(&gitlab_layout, REVIEW_ADDRESS)
            .len()
    }

    #[test]
    fn a_step_takes_issues_until_its_places_and_its_belt_are_full() {
        let place_count_of_review: usize = 2;
        let issue_count_on_full_belt: usize = 3;
        for seed in SEEDS {
            assert_eq!(
                issue_count_in_full_review(seed),
                place_count_of_review + issue_count_on_full_belt,
                "seed {seed}"
            );
        }
    }

    #[test]
    fn an_issue_moves_at_most_one_step_at_a_time() {
        let gitlab_layout: GitlabLayout = example_layout();
        let mut world: World = empty_world();
        let issue_id: i64 = example_issue()
            .labelled(&["cat::dev", "dev::doing"])
            .add_to(&mut world);
        // Moved until it leaves the first step: it is then at the second, not further.
        while position_of(&gitlab_layout, world.issue(issue_id))
            == IssuePosition::AtStep(DOING_ADDRESS)
        {
            move_issues_forward(&mut world, &gitlab_layout, moved_at());
        }
        assert_eq!(
            position_of(&gitlab_layout, world.issue(issue_id)),
            IssuePosition::AtStep(REVIEW_ADDRESS)
        );
    }
}
