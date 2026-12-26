//! Which lines take a work item: by their category, by their restriction, and among the belts of one process the first.

use factory_domain::client::Client;
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label::Label;
use factory_domain::line::Line;
use factory_domain::line::LineOnly;
use factory_domain::step::Step;
use factory_domain::work_item::WorkItem;

use crate::client_of::client_of;
use crate::line_labels::line_labels;
use crate::step_address::StepAddress;

/// Whether the item carries the category of a line other than `line`, naming another category.
pub fn carries_another_category(
    floor_configuration: &FloorConfiguration,
    line: &Line,
    work_item: &WorkItem,
) -> bool {
    floor_configuration.lines.iter().any(|other_line: &Line| {
        other_line.category != line.category
            && other_line
                .category
                .as_ref()
                .is_some_and(|category: &Label| work_item.labels.contains(category))
    })
}

/// Whether the restriction of the line takes the work item: its client, whether it was created by e-mail, and whether it
/// carries the category of another line. A line without a restriction takes them all.
pub fn restriction_takes(
    floor_configuration: &FloorConfiguration,
    line: &Line,
    work_item: &WorkItem,
) -> bool {
    let Some(line_only): &Option<LineOnly> = &line.only else {
        return true;
    };
    let takes_client: bool = match &line_only.client {
        None => true,
        Some(client_key) => client_of(&floor_configuration.clients, work_item)
            .is_some_and(|client: &Client| &client.key == client_key),
    };
    let takes_origin: bool = match line_only.by_email {
        None => true,
        Some(created_by_email) => created_by_email == work_item.created_by_email,
    };
    let takes_categories: bool = !line_only.no_other_category
        || !carries_another_category(floor_configuration, line, work_item);
    takes_client && takes_origin && takes_categories
}

/// Whether the category of the line takes the work item: the line names none, or the work item carries it.
pub fn category_takes(line: &Line, work_item: &WorkItem) -> bool {
    line.category
        .as_ref()
        .is_none_or(|category: &Label| work_item.labels.contains(category))
}

/// Whether the line takes the work item, by its category and by its restriction.
pub fn line_takes(
    floor_configuration: &FloorConfiguration,
    line: &Line,
    work_item: &WorkItem,
) -> bool {
    category_takes(line, work_item) && restriction_takes(floor_configuration, line, work_item)
}

/// Whether two lines are belts of one process: they declare the same category, or share a step, storage, exit or parked label.
fn are_belts_of_one_process(line: &Line, other_line: &Line) -> bool {
    (line.category.is_some() && line.category == other_line.category)
        || line_labels(line).any(|label: &Label| {
            line_labels(other_line).any(|other_label: &Label| other_label == label)
        })
}

/// A line that takes a work item, with its index in the order of the configuration.
#[derive(Clone, Copy)]
pub struct TakingLine<'a> {
    pub line_index: usize,
    pub line: &'a Line,
}

/// The lines for which `takes` holds, without the belts of one process that come after another of them: among those a
/// work item goes to the first, in file order, that takes it.
pub fn first_taking_lines(
    floor_configuration: &FloorConfiguration,
    takes: impl Fn(&Line) -> bool,
) -> Vec<TakingLine<'_>> {
    let all_taking_lines: Vec<TakingLine> = floor_configuration
        .lines
        .iter()
        .enumerate()
        .filter(|(_, line): &(usize, &Line)| takes(line))
        .map(|(line_index, line): (usize, &Line)| TakingLine { line_index, line })
        .collect();
    let is_first_of_its_process = |taking_line: &TakingLine| {
        !all_taking_lines
            .iter()
            .take_while(|earlier_line: &&TakingLine<'_>| {
                earlier_line.line_index < taking_line.line_index
            })
            .any(|earlier_line: &TakingLine<'_>| {
                are_belts_of_one_process(earlier_line.line, taking_line.line)
            })
    };
    all_taking_lines
        .iter()
        .copied()
        .filter(is_first_of_its_process)
        .collect()
}

/// The steps of the lines, in file order, each with its address on the floor.
pub fn steps_of<'a>(
    taking_lines: &'a [TakingLine],
) -> impl Iterator<Item = (StepAddress, &'a Step)> {
    taking_lines
        .iter()
        .flat_map(|taking_line: &TakingLine<'_>| {
            taking_line
                .line
                .steps
                .iter()
                .enumerate()
                .map(|(step_index, step): (usize, &Step)| {
                    let step_address: StepAddress = StepAddress {
                        line_index: taking_line.line_index,
                        step_index,
                    };
                    (step_address, step)
                })
        })
}
