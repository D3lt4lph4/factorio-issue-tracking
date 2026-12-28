use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::line_of_work_item::no_line_reason::NoLineReason;
use factory_domain::computed::ore_patches::OrePatch;
use factory_domain::computed::ore_patches::ore_work_item::OreWorkItem;
use factory_domain::computed::served_floor::floor_snapshot::FloorSnapshot;
use factory_domain::label::Label;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::lines_taking_work_item::{is_chosen_main_label, lines_taking_work_item};
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_floor_configurations::{
    every_small_floor_configuration, sizes_of_many_restrictions,
};
use crate::small_work_items::{every_small_work_item, floor_snapshot_of, readable_work_item};

/// That there is a reason is carried by the type of a work item in the ore; that it is the true one is not.
#[test]
fn a_work_item_in_the_ore_says_why_no_line_holds_it() {
    for largest_size in sizes_of_many_restrictions() {
        let work_items: Vec<WorkItem> =
            every_small_work_item(&largest_size.labels_deciding_the_line());
        check_on_accepted_floor_configurations(
            "ore has a reason",
            every_small_floor_configuration(&largest_size),
            |floor_configuration: &FloorConfiguration| {
                assert_every_reason_is_true(floor_configuration, &work_items)
            },
        );
    }
}

/// Returns how many work items are in the ore.
fn assert_every_reason_is_true(
    floor_configuration: &FloorConfiguration,
    work_items: &[WorkItem],
) -> usize {
    let floor_snapshot: FloorSnapshot = floor_snapshot_of(floor_configuration, work_items);
    let ore_work_items: Vec<&OreWorkItem> = floor_snapshot
        .ore_patches
        .iter()
        .flat_map(|ore_patch: &OrePatch| &ore_patch.ore_work_items)
        .collect();
    for ore_work_item in &ore_work_items {
        let work_item: &WorkItem = work_items
            .iter()
            .find(|work_item: &&WorkItem| {
                work_item.id == ore_work_item.stray_work_item.work_item_id
            })
            .expect("the ore holds a work item that is not on the floor");
        let no_line_reason: &NoLineReason = &ore_work_item.no_line_reason;
        assert!(
            lines_taking_work_item(floor_configuration, work_item).is_empty()
                && is_true_reason(no_line_reason, floor_configuration, work_item),
            "a work item in the ore gives a reason that is not true of it: {no_line_reason:?}\n{}\n{}",
            readable_floor_configuration(floor_configuration),
            readable_work_item(work_item)
        );
    }
    ore_work_items.len()
}

/// What each reason says, for a work item that no line takes.
fn is_true_reason(
    no_line_reason: &NoLineReason,
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
) -> bool {
    let carried_main_labels: Vec<&Label> = carried_main_labels(floor_configuration, work_item);
    let has_chosen_main_label: bool = carried_main_labels.iter().any(|main_label: &&Label| {
        is_chosen_main_label(main_label, floor_configuration, work_item)
    });
    match no_line_reason {
        NoLineReason::NoMainLabel => carried_main_labels.is_empty(),
        NoLineReason::MainLabelsWithoutPriority { main_labels } => {
            main_labels.len() > 1
                && main_labels.iter().eq(carried_main_labels)
                && !has_chosen_main_label
        }
        NoLineReason::NotTakenByLinesOfMainLabel { main_label } => {
            is_chosen_main_label(main_label, floor_configuration, work_item)
        }
    }
}

/// The main labels of lines that the work item carries, each once, in the order of the lines.
fn carried_main_labels<'a>(
    floor_configuration: &'a FloorConfiguration,
    work_item: &WorkItem,
) -> Vec<&'a Label> {
    let lines: &[Line] = &floor_configuration.lines;
    lines
        .iter()
        .enumerate()
        .filter(|(line_index, line): &(usize, &Line)| {
            let is_first_line_of_main_label: bool = lines[..*line_index]
                .iter()
                .all(|earlier_line: &Line| earlier_line.main_label != line.main_label);
            is_first_line_of_main_label && work_item.labels.contains(&line.main_label)
        })
        .map(|(_, line): (usize, &Line)| &line.main_label)
        .collect()
}
