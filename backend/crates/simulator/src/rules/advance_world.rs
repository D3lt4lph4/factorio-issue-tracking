//! One advance of the world: some work is done on every line.

mod finish_last_steps;
mod leave_by_exits;
mod move_chance_percent;
mod move_issues_forward;
mod move_to_step;
mod new_issues_arrive;
mod place_new_issue;
mod pull_from_storages;
mod spawn_fed_issues;
mod worked_issue_ids;

use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::rules::advance_world::finish_last_steps::finish_last_steps;
use crate::rules::advance_world::leave_by_exits::leave_by_exits;
use crate::rules::advance_world::move_issues_forward::move_issues_forward;
use crate::rules::advance_world::new_issues_arrive::new_issues_arrive;
use crate::rules::advance_world::pull_from_storages::pull_from_storages;
use crate::world::World;

/// Moves the world one step forward at `now`: finished issues close (spawning or releasing), issues move on, storages
/// feed free places, some issues leave by an exit, new ones arrive. Every change is stamped `now`.
pub fn advance_world(world: &mut World, gitlab_layout: &GitlabLayout, now: DateTime<Utc>) {
    world.advance_count += 1;
    finish_last_steps(world, gitlab_layout, now);
    move_issues_forward(world, gitlab_layout, now);
    pull_from_storages(world, gitlab_layout, now);
    leave_by_exits(world, gitlab_layout, now);
    new_issues_arrive(world, gitlab_layout, now);
}

#[cfg(test)]
mod tests {
    use crate::world::issue::Issue;
    use crate::world::label_change::LabelChange;
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{example_layout, example_now, example_world};

    const ADVANCE_COUNT: u32 = 5;

    fn advanced_at() -> DateTime<Utc> {
        example_now() + Duration::hours(1)
    }

    fn advanced_example_world() -> World {
        let gitlab_layout: GitlabLayout = example_layout();
        let mut world: World = example_world(&gitlab_layout);
        for _ in 0..ADVANCE_COUNT {
            advance_world(&mut world, &gitlab_layout, advanced_at());
        }
        world
    }

    #[test]
    fn the_advances_are_counted() {
        assert_eq!(advanced_example_world().advance_count, ADVANCE_COUNT);
    }

    #[test]
    fn every_label_change_of_an_advance_is_stamped_with_its_instant() {
        let label_change_count_before: usize = example_world(&example_layout()).label_changes.len();
        let world: World = advanced_example_world();
        let new_label_changes: &[LabelChange] = &world.label_changes[label_change_count_before..];
        assert!(!new_label_changes.is_empty());
        assert!(
            new_label_changes
                .iter()
                .all(|label_change: &LabelChange| label_change.changed_at == advanced_at())
        );
    }

    #[test]
    fn a_few_advances_change_some_issues_but_fewer_than_half() {
        let world: World = advanced_example_world();
        let changed_issue_count: usize = world
            .issues
            .iter()
            .filter(|issue: &&Issue| issue.updated_at == advanced_at())
            .count();
        assert!(changed_issue_count > 0);
        assert!(changed_issue_count < world.issues.len() / 2);
    }

    #[test]
    fn two_worlds_from_the_same_seed_advance_identically() {
        let world: World = advanced_example_world();
        let other_world: World = advanced_example_world();
        assert_eq!(world.issues, other_world.issues);
        assert_eq!(world.label_changes, other_world.label_changes);
    }
}
