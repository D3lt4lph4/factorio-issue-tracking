//! Which lines take a work item, as the product says it and apart from how the program computes it. Nothing here keeps two
//! lines from taking the same one.

use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::label::Label;

/// Of the lines with the chosen main label, every restricted one that accepts the work item; when none does, every one
/// without a restriction.
pub fn lines_taking_work_item<'a>(
    floor_configuration: &'a FloorConfiguration,
    work_item: &WorkItem,
) -> Vec<&'a Line> {
    let lines_of_chosen_main_label: Vec<&Line> = floor_configuration
        .lines
        .iter()
        .filter(|line: &&Line| {
            is_chosen_main_label(&line.main_label, floor_configuration, work_item)
        })
        .collect();
    let accepting_restricted_lines: Vec<&Line> = lines_of_chosen_main_label
        .iter()
        .copied()
        .filter(|line: &&Line| {
            line.only.as_ref().is_some_and(|line_only: &LineOnly| {
                accepts(line_only, floor_configuration, work_item)
            })
        })
        .collect();
    if !accepting_restricted_lines.is_empty() {
        return accepting_restricted_lines;
    }
    lines_of_chosen_main_label
        .into_iter()
        .filter(|line: &&Line| line.only.is_none())
        .collect()
}

/// The work item carries it, and the priority puts it before every other main label the work item carries.
pub fn is_chosen_main_label(
    main_label: &Label,
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
) -> bool {
    work_item.labels.contains(main_label)
        && floor_configuration
            .lines
            .iter()
            .map(|line: &Line| &line.main_label)
            .filter(|other_main_label: &&Label| {
                *other_main_label != main_label && work_item.labels.contains(other_main_label)
            })
            .all(|other_main_label: &Label| {
                comes_before(
                    main_label,
                    other_main_label,
                    &floor_configuration.main_label_priority,
                )
            })
}

/// False when either is not listed: no order is known between them.
fn comes_before(main_label: &Label, other_main_label: &Label, priority: &[Label]) -> bool {
    let position_of = |searched_label: &Label| -> Option<usize> {
        priority
            .iter()
            .position(|listed_label: &Label| listed_label == searched_label)
    };
    match (position_of(main_label), position_of(other_main_label)) {
        (Some(position), Some(other_position)) => position < other_position,
        _ => false,
    }
}

fn accepts(
    line_only: &LineOnly,
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
) -> bool {
    let accepts_client: bool = line_only.client.is_none()
        || line_only.client.as_deref() == client_key_of(floor_configuration, work_item);
    let accepts_origin: bool = line_only.by_email != Some(!work_item.created_by_email);
    accepts_client && accepts_origin
}

/// The first client of the configuration whose label the work item carries. The small clients have no projects.
fn client_key_of<'a>(
    floor_configuration: &'a FloorConfiguration,
    work_item: &WorkItem,
) -> Option<&'a str> {
    floor_configuration
        .clients
        .iter()
        .find(|client: &&Client| {
            client
                .label
                .as_ref()
                .is_some_and(|label: &Label| work_item.labels.contains(label))
        })
        .map(|client: &Client| client.key.as_str())
}
