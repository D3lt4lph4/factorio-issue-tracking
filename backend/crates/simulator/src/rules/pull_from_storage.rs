use chrono::{DateTime, Utc};

use crate::rules::storage_priority::priority_of;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::simulated_users::SIMULATED_USERS;
use crate::world::world_state::World;

/// Free places on the first step of a line with a storage are filled from it: the lowest priority number first,
/// items without a priority last, the longest stored first among equals. The item leaves the storage and starts the step.
pub fn pull_from_storage(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    for line in 0..setup.factory.lines.len() {
        let Some(storage) = &setup.factory.lines[line].storage else {
            continue;
        };
        let first = &setup.factory.lines[line].steps[0];
        let working = world.open_issue_ids_at_step(setup, line, 0).len();
        let free = (first.places as usize).saturating_sub(working);
        let mut stored: Vec<(u32, DateTime<Utc>, i64)> = world
            .open_issue_ids_in_storage(setup, line)
            .into_iter()
            .map(|id| {
                (
                    priority_of(world.issue(id), &storage.priority_prefix),
                    world.label_added_at(id, &storage.label),
                    id,
                )
            })
            .collect();
        stored.sort();
        for (_, _, id) in stored.into_iter().take(free) {
            world.remove_label(id, &storage.label, now);
            world.add_label(id, &first.label, now);
            let user = world.random.pick(&SIMULATED_USERS).to_string();
            world.issue_mut(id).assignees = vec![user];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT, example_now, example_setup};

    fn store(world: &mut World, priority: Option<&str>, hours_ago: i64) -> i64 {
        let at = example_now() - chrono::Duration::hours(hours_ago);
        let id = world.create_issue("g/development", "t".into(), vec![], at);
        world.add_label(id, "dev::backlog", at);
        if let Some(priority) = priority {
            world.add_label(id, priority, at);
        }
        id
    }

    #[test]
    fn free_places_take_the_highest_priority_then_the_oldest() {
        let setup = example_setup();
        let mut world = World::new(1);
        let none = store(&mut world, None, 100);
        let low = store(&mut world, Some("priority::4"), 50);
        let old_high = store(&mut world, Some("priority::1"), 20);
        let new_high = store(&mut world, Some("priority::1"), 10);
        // Doing has 4 places, 2 are taken.
        for _ in 0..2 {
            let id = world.create_issue("g/development", "w".into(), vec![], example_now());
            world.add_label(id, "dev::doing", example_now());
        }
        let now = example_now() + chrono::Duration::hours(1);
        pull_from_storage(&mut world, &setup, now);
        let started: Vec<i64> = world.open_issue_ids_at_step(&setup, DEVELOPMENT, 0);
        assert!(started.contains(&old_high) && started.contains(&new_high));
        assert!(!started.contains(&low) && !started.contains(&none));
        assert!(
            !world
                .issue(old_high)
                .labels
                .contains(&"dev::backlog".to_string())
        );
        assert!(
            world
                .issue(old_high)
                .labels
                .contains(&"priority::1".to_string())
        );
    }
}
