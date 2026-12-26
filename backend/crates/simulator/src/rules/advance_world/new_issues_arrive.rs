use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::rules::advance_world::place_new_issue::{ArrivingIssue, place_new_issue};
use crate::rules::random_feature_index::random_feature_index;
use crate::world::World;
use crate::world::random::Random;

const TWO_ARRIVALS_CHANCE_PERCENT: usize = 5;
/// When two do not arrive.
const ONE_ARRIVAL_CHANCE_PERCENT: usize = 15;
const FEATURE_CHANCE_PERCENT: usize = 70;

/// On the lines that no other line feeds (where work enters the floor) a new issue arrives now and then, once in a while two.
pub fn new_issues_arrive(world: &mut World, gitlab_layout: &GitlabLayout, now: DateTime<Utc>) {
    for line_index in 0..gitlab_layout.simulated_lines.len() {
        if gitlab_layout.is_fed(line_index) {
            continue;
        }
        for _ in 0..random_arriving_issue_count(&mut world.random) {
            let arriving_issue: ArrivingIssue = ArrivingIssue {
                line_index,
                feature_index: random_feature_index(world, FEATURE_CHANCE_PERCENT),
                arrived_at: now,
            };
            place_new_issue(world, gitlab_layout, &arriving_issue);
        }
    }
}

fn random_arriving_issue_count(random: &mut Random) -> usize {
    let two_arrive: bool = random.chance(TWO_ARRIVALS_CHANCE_PERCENT);
    if two_arrive {
        return 2;
    }
    let one_arrives: bool = random.chance(ONE_ARRIVAL_CHANCE_PERCENT);
    if one_arrives { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT_LINE_INDEX, empty_world, example_layout, example_now};

    /// Enough for issues to arrive on every line that may receive some.
    const ARRIVAL_ROUND_COUNT: usize = 100;
    /// The number, within its project, of the first issue created there.
    const FIRST_ISSUE_IID: i64 = 1;

    fn world_after_many_arrivals() -> World {
        let mut world: World = empty_world();
        for _ in 0..ARRIVAL_ROUND_COUNT {
            new_issues_arrive(&mut world, &example_layout(), example_now());
        }
        world
    }

    #[test]
    fn issues_arrive_on_every_line_that_is_not_fed() {
        let world: World = world_after_many_arrivals();
        for project_path in [
            "example-group/functional",
            "example-group/bugs",
            "example-group/technical",
        ] {
            assert!(
                world
                    .issue_in_project(project_path, FIRST_ISSUE_IID)
                    .is_some()
            );
        }
    }

    #[test]
    fn no_issue_arrives_on_a_fed_line() {
        let fed_project_path: &String =
            &example_layout().simulated_lines[DEVELOPMENT_LINE_INDEX].project_path;
        let world: World = world_after_many_arrivals();
        assert!(
            world
                .issue_in_project(fed_project_path, FIRST_ISSUE_IID)
                .is_none()
        );
    }
}
