use chrono::{DateTime, Utc};

use crate::rules::place_new_item::place_new_item;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// When an item of a feeding line is finished, one to four items for the fed line are created, in the same feature.
pub fn spawn_fed_items(
    world: &mut World,
    setup: &SimulatedSetup,
    finished_issue_id: i64,
    fed_line: usize,
    now: DateTime<Utc>,
) {
    let feature = world.issue(finished_issue_id).feature;
    for _ in 0..world.random.between(1, 4) {
        place_new_item(world, setup, fed_line, feature, now);
    }
}
