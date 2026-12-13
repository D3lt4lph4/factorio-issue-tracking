use chrono::{DateTime, Duration, Utc};

use crate::rules::backdated_journey::{Journey, create_item_with_journey};
use crate::world::duration_in_days::days;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Spreads `count` open items over the steps of a line (for a line that feeds another one and has no storage),
/// many more than its places: some are late.
pub fn seed_spread_items(
    world: &mut World,
    setup: &SimulatedSetup,
    line: usize,
    count: u32,
    now: DateTime<Utc>,
    history_floor: DateTime<Utc>,
) {
    let steps = &setup.factory.lines[line].steps;
    for _ in 0..count {
        let index = world.random.below(steps.len());
        let stay = steps[index].expected_days * world.random.fraction() * 2.6;
        let feature = world.random_feature(80);
        let journey = Journey {
            line_index: line,
            through_step: Some(index),
            entered_last_at: now - Duration::hours(1) - days(stay),
            feature,
            assigned: true,
        };
        create_item_with_journey(world, setup, &journey, history_floor);
    }
}
