use chrono::{DateTime, Utc};

use crate::rules::place_new_item::place_new_item;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// On the lines that no other line feeds (where work enters the factory) a new item arrives now and then, once in a while two.
pub fn new_requirements_arrive(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    for line in 0..setup.factory.lines.len() {
        if setup.is_fed(line) {
            continue;
        }
        let arrivals = if world.random.chance(5) {
            2
        } else if world.random.chance(15) {
            1
        } else {
            0
        };
        for _ in 0..arrivals {
            let feature = world.random_feature(70);
            place_new_item(world, setup, line, feature, now);
        }
    }
}
