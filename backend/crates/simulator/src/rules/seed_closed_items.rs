use chrono::{DateTime, Duration, Utc};

use crate::rules::backdated_journey::{Journey, create_item_with_journey};
use crate::world::duration_in_days::days;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// How many items of the past left each exit of a line.
const EXITED_PER_EXIT: u32 = 4;

/// Items of the past: `finished` items that went through the whole line and closed (released on a line that ends,
/// finished on a line that feeds another), and a few that left by each exit. All closed within the last five weeks.
pub fn seed_closed_items(
    world: &mut World,
    setup: &SimulatedSetup,
    line: usize,
    finished: u32,
    now: DateTime<Utc>,
    history_floor: DateTime<Utc>,
) {
    let line_config = &setup.factory.lines[line];
    let last = line_config.steps.len() - 1;
    for _ in 0..finished {
        let closed_at = now - Duration::days(1) - days(world.random.fraction() * 34.0);
        let stay = line_config.steps[last].expected_days * world.random.between_fractions(0.3, 1.2);
        let feature = world.random_feature(75);
        let journey = Journey {
            line_index: line,
            through_step: Some(last),
            entered_last_at: closed_at - days(stay),
            feature,
            assigned: true,
        };
        let id = create_item_with_journey(world, setup, &journey, history_floor);
        world.close_issue(id, closed_at);
    }
    for exit in &line_config.exits {
        for _ in 0..EXITED_PER_EXIT {
            let step = world
                .random
                .below(line_config.steps.len().saturating_sub(1).max(1));
            let left_at = now - Duration::days(1) - days(world.random.fraction() * 34.0);
            let stay =
                line_config.steps[step].expected_days * world.random.between_fractions(0.3, 1.2);
            let feature = world.random_feature(75);
            let journey = Journey {
                line_index: line,
                through_step: Some(step),
                entered_last_at: left_at - days(stay),
                feature,
                assigned: true,
            };
            let id = create_item_with_journey(world, setup, &journey, history_floor);
            world.remove_label(id, &line_config.steps[step].label, left_at);
            world.add_label(id, &exit.label, left_at);
            world.close_issue(id, left_at);
        }
    }
}
