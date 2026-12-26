use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::world::World;

/// The issues worked on at a step: those there longest, as many as the step has places. The others wait.
pub fn worked_issue_ids(
    world: &World,
    gitlab_layout: &GitlabLayout,
    step_address: StepAddress,
) -> Vec<i64> {
    let mut issue_ids: Vec<i64> = world.open_issue_ids_at_step(gitlab_layout, step_address);
    issue_ids.truncate(gitlab_layout.step_at(step_address).places as usize);
    issue_ids
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{REVIEW_ADDRESS, example_layout, example_now, issue_created_at};

    #[test]
    fn the_issues_there_longest_take_the_places_of_the_step() {
        let mut world: World = World::new(1);
        let [newest_issue_id, oldest_issue_id, middle_issue_id]: [i64; 3] =
            [1, 30, 20].map(|hours_at_step| {
                issue_created_at(example_now() - Duration::hours(hours_at_step))
                    .labelled(&["dev::review"])
                    .add_to(&mut world)
            });
        let worked_issue_ids: Vec<i64> =
            worked_issue_ids(&world, &example_layout(), REVIEW_ADDRESS);
        assert_eq!(worked_issue_ids, [oldest_issue_id, middle_issue_id]);
        assert!(!worked_issue_ids.contains(&newest_issue_id));
    }
}
