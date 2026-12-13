use chrono::{DateTime, Utc};

use crate::rules::move_chance::move_chance_percent;
use crate::rules::spawn_fed_items::spawn_fed_items;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Items working at the last step of a line are finished now and then: they close. On a line that feeds another line
/// this spawns items for the fed line; on a line that ends, the closed item is released.
pub fn finish_last_steps(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    for line in 0..setup.factory.lines.len() {
        let steps = &setup.factory.lines[line].steps;
        let last = steps.len() - 1;
        let chance = move_chance_percent(&steps[last]);
        let places = steps[last].places as usize;
        let working = world.open_issue_ids_at_step(setup, line, last);
        for id in working.into_iter().take(places) {
            if !world.random.chance(chance) {
                continue;
            }
            world.close_issue(id, now);
            if let Some(fed_line) = setup.fed_line(line) {
                spawn_fed_items(world, setup, id, fed_line, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT, example_now, example_setup, example_world};

    #[test]
    fn finished_requirements_close_and_feed_the_development_storage_in_their_feature() {
        let setup = example_setup();
        let mut world = example_world(&setup);
        let now = example_now() + chrono::Duration::days(1);
        let stored_before = world.open_issue_ids_in_storage(&setup, DEVELOPMENT).len();
        let issues_before = world.issues.len();
        for _ in 0..4 {
            finish_last_steps(&mut world, &setup, now);
        }
        let new_issues = &world.issues[issues_before..];
        assert!(!new_issues.is_empty());
        assert!(
            new_issues
                .iter()
                .all(|issue| issue.project_path == "example-group/development")
        );
        assert!(world.open_issue_ids_in_storage(&setup, DEVELOPMENT).len() > stored_before);
        let closed_now: Vec<_> = world.issues[..issues_before]
            .iter()
            .filter(|issue| issue.closed_at == Some(now))
            .collect();
        assert!(
            closed_now
                .iter()
                .any(|issue| issue.project_path.ends_with("/functional"))
        );
    }

    #[test]
    fn released_items_of_the_ending_line_are_closed_without_spawning() {
        let setup = example_setup();
        let mut world = example_world(&setup);
        let now = example_now() + chrono::Duration::days(1);
        for _ in 0..10 {
            finish_last_steps(&mut world, &setup, now);
        }
        let released = world
            .issues
            .iter()
            .filter(|issue| {
                issue.closed_at == Some(now) && issue.project_path.ends_with("/development")
            })
            .count();
        assert!(released >= 1);
    }
}
