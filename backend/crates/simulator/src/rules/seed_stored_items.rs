use chrono::{DateTime, Duration, Utc};

use crate::rules::backdated_journey::{Journey, create_item_with_journey};
use crate::world::duration_in_days::days;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Fills the storage of a line with `count` items, stored between an hour and about two months ago, most of them with a priority.
pub fn seed_stored_items(
    world: &mut World,
    setup: &SimulatedSetup,
    line: usize,
    count: u32,
    now: DateTime<Utc>,
    history_floor: DateTime<Utc>,
) {
    for _ in 0..count {
        let age = Duration::hours(1) + days(world.random.fraction() * 57.0);
        let feature = world.random_feature(70);
        let journey = Journey {
            line_index: line,
            through_step: None,
            entered_last_at: now - age,
            feature,
            assigned: false,
        };
        create_item_with_journey(world, setup, &journey, history_floor);
    }
}
