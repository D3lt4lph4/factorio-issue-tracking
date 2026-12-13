use chrono::{DateTime, Duration, Utc};

use crate::rules::backdated_journey::{Journey, create_item_with_journey};
use crate::world::duration_in_days::days;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// How many items beyond its places wait before the bottleneck step.
const QUEUE_BEFORE_BOTTLENECK: u32 = 3;

/// The step that gets a queue: the first one needing a merge request or reviewer, otherwise the second step.
pub fn bottleneck_step(setup: &SimulatedSetup, line: usize) -> Option<usize> {
    let steps = &setup.factory.lines[line].steps;
    steps
        .iter()
        .position(|step| !step.requires.is_empty())
        .or((steps.len() > 1).then_some(1))
}

/// Puts items on the steps of a line, about as many as each step has places, and a queue before the bottleneck step.
pub fn seed_started_items(
    world: &mut World,
    setup: &SimulatedSetup,
    line: usize,
    now: DateTime<Utc>,
    history_floor: DateTime<Utc>,
) {
    let bottleneck = bottleneck_step(setup, line);
    let steps = &setup.factory.lines[line].steps;
    for (index, step) in steps.iter().enumerate() {
        let queue = if Some(index) == bottleneck {
            QUEUE_BEFORE_BOTTLENECK
        } else {
            0
        };
        let missing =
            u32::from(index > 0 && queue == 0 && step.places > 1 && world.random.chance(40));
        let count = (step.places + queue).saturating_sub(missing);
        let slowest = if queue > 0 { 4.0 } else { 1.8 };
        for _ in 0..count {
            let stay = step.expected_days * world.random.fraction() * slowest;
            let feature = world.random_feature(70);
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
}
