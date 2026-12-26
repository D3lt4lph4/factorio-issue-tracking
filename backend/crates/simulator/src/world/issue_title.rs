use crate::gitlab_layout::GitlabLayout;
use crate::world::World;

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
pub fn new_title(world: &mut World, gitlab_layout: &GitlabLayout) -> String {
    let task_number: u32 = world.next_task_number;
    world.next_task_number += 1;
    let subject: &str = world.random.pick(&SUBJECTS);
    match &gitlab_layout.task_identifier_shape {
        Some(task_identifier_shape) => {
            format!(
                "{} {subject}",
                task_identifier_shape.identifier(task_number)
            )
        }
        None => format!("{subject} ({task_number})"),
    }
}

/// The title without its task identifier, to make an issue fail the identifier check.
pub fn title_without_identifier(title: &str) -> String {
    let (_, subject): (&str, &str) = title
        .split_once(' ')
        .expect("a title has at least two words");
    subject.to_string()
}
