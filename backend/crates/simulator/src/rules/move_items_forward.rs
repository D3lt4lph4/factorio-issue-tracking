use chrono::{DateTime, Utc};

use crate::rules::move_chance::move_chance_percent;
use crate::rules::move_to_step::move_to_step;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// How many items may wait on the belt before a station: a step takes items while it holds fewer than its places plus this.
pub const BELT_ROOM: usize = 3;

/// Items working at a step (the ones there longest, as many as it has places) move on to the next step with the step's chance,
/// as long as the next step has room. Steps are handled from the last to the first so that places freed ahead are used.
pub fn move_items_forward(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    for line in 0..setup.factory.lines.len() {
        let steps = &setup.factory.lines[line].steps;
        for step in (0..steps.len() - 1).rev() {
            let chance = move_chance_percent(&steps[step]);
            let room = steps[step + 1].places as usize + BELT_ROOM;
            let working: Vec<i64> = world
                .open_issue_ids_at_step(setup, line, step)
                .into_iter()
                .take(steps[step].places as usize)
                .collect();
            let mut waiting_ahead = world.open_issue_ids_at_step(setup, line, step + 1).len();
            for id in working {
                if waiting_ahead < room && world.random.chance(chance) {
                    move_to_step(world, setup, id, line, step, step + 1, now);
                    waiting_ahead += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT, example_now, example_setup, example_world};

    #[test]
    fn items_move_one_step_at_a_time_and_the_next_step_never_overfills() {
        let setup = example_setup();
        let mut world = example_world(&setup);
        let now = example_now() + chrono::Duration::hours(1);
        let review_places = setup.factory.lines[DEVELOPMENT].steps[1].places as usize;
        let changes_before = world.label_changes.len();
        let at_review_before = world.open_issue_ids_at_step(&setup, DEVELOPMENT, 1).len();
        for _ in 0..30 {
            move_items_forward(&mut world, &setup, now);
            let at_review = world.open_issue_ids_at_step(&setup, DEVELOPMENT, 1).len();
            assert!(at_review <= (review_places + BELT_ROOM).max(at_review_before));
        }
        assert!(world.label_changes.len() > changes_before);
        assert!(
            world.label_changes[changes_before..]
                .iter()
                .all(|change| change.at == now)
        );
    }
}
