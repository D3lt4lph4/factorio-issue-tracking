use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

const SUBJECTS: [&str; 16] = [
    "Export the monthly figures",
    "Validate the address on input",
    "Show the status in the list",
    "Rename the settings page",
    "Handle an empty answer from the service",
    "Add a filter by owner",
    "Keep the selection after a reload",
    "Explain the error to the user",
    "Retry the failed upload",
    "Round the totals consistently",
    "Hide the archived entries",
    "Sort the table by date",
    "Log who changed the record",
    "Speed up the first page",
    "Translate the confirmation text",
    "Limit the size of attachments",
];

/// A new title with the next task identifier when the configuration shows what one looks like.
pub fn new_title(world: &mut World, setup: &SimulatedSetup) -> String {
    let number = world.next_task_number;
    world.next_task_number += 1;
    let subject = *world.random.pick(&SUBJECTS);
    match &setup.task_identifier {
        Some(shape) => format!("{} {subject}", shape.identifier(number)),
        None => format!("{subject} ({number})"),
    }
}

/// The title without its task identifier, to make an item fail the identifier check.
pub fn title_without_identifier(title: &str) -> String {
    title
        .split_once(' ')
        .map_or(title, |(_, subject)| subject)
        .to_string()
}
