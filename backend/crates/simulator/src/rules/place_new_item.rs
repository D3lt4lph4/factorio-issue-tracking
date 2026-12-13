use chrono::{DateTime, Utc};

use crate::rules::storage_priority::random_priority;
use crate::world::issue_title::new_title;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Creates a new issue of a line, in its storage (with a priority, usually) or on its first step when it has no storage.
pub fn place_new_item(
    world: &mut World,
    setup: &SimulatedSetup,
    line: usize,
    feature: Option<usize>,
    now: DateTime<Utc>,
) -> i64 {
    let title = new_title(world, setup);
    let id = world.create_issue(&setup.line_projects[line], title, Vec::new(), now);
    world.schedule_issue(id, now);
    if let Some(feature) = feature {
        world.assign_feature(setup, id, feature, now);
    }
    let line = &setup.factory.lines[line];
    match &line.storage {
        Some(storage) => {
            world.add_label(id, &storage.label, now);
            if let Some(priority) = random_priority(&mut world.random) {
                world.add_label(id, &format!("{}{priority}", storage.priority_prefix), now);
            }
        }
        None => world.add_label(id, &line.steps[0].label, now),
    }
    id
}
