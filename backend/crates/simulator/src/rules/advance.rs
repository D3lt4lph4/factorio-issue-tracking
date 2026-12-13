use chrono::{DateTime, Utc};

use crate::rules::finish_last_steps::finish_last_steps;
use crate::rules::leave_by_exit::leave_by_exit;
use crate::rules::move_items_forward::move_items_forward;
use crate::rules::new_requirements_arrive::new_requirements_arrive;
use crate::rules::pull_from_storage::pull_from_storage;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Moves the world one step forward at `now`: finished items close (spawning or releasing), items move on, storages
/// feed free places, some items leave by an exit, new requirements arrive. Every change is a label change stamped `now`.
pub fn advance(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    world.advance_count += 1;
    finish_last_steps(world, setup, now);
    move_items_forward(world, setup, now);
    pull_from_storage(world, setup, now);
    leave_by_exit(world, setup, now);
    new_requirements_arrive(world, setup, now);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::summarize_world::summarize_world;
    use crate::test_fixtures::{example_now, example_setup, example_world};

    #[test]
    fn advancing_changes_the_world_and_stamps_everything_with_now() {
        let setup = example_setup();
        let mut world = example_world(&setup);
        let before = summarize_world(&world, &setup);
        let changes_before = world.label_changes.len();
        let now = example_now() + chrono::Duration::hours(1);
        for _ in 0..3 {
            advance(&mut world, &setup, now);
        }
        assert_eq!(world.advance_count, 3);
        assert_ne!(summarize_world(&world, &setup).lines, before.lines);
        assert!(world.label_changes.len() > changes_before);
        assert!(
            world.label_changes[changes_before..]
                .iter()
                .all(|change| change.at == now)
        );
        let touched = world
            .issues
            .iter()
            .filter(|issue| issue.updated_at == now)
            .count();
        assert!(touched > 0 && touched < world.issues.len());
    }

    #[test]
    fn two_worlds_from_the_same_seed_advance_identically() {
        let setup = example_setup();
        let now = example_now() + chrono::Duration::hours(1);
        let mut first = example_world(&setup);
        let mut second = example_world(&setup);
        for _ in 0..5 {
            advance(&mut first, &setup, now);
            advance(&mut second, &setup, now);
        }
        assert_eq!(first.issues, second.issues);
        assert_eq!(first.label_changes, second.label_changes);
    }
}
