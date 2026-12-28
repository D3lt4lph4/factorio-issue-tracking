use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::served_floor::floor_snapshot::FloorSnapshot;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_floor_configurations::{
    EXIT_LABEL, LargestSize, LineParts, PARKED_LABEL, STORAGE_LABEL,
    every_small_floor_configuration,
};
use crate::small_work_items::{every_small_work_item, floor_snapshot_of, readable_work_item};
use crate::sound_floor_configuration::STEP_LABEL;

/// A place where the floor snapshot shows the work item.
#[derive(Debug, Clone, Copy, PartialEq)]
enum PlaceOnFloor<'a> {
    Station { line_key: &'a str },
    Storage { line_key: &'a str },
    ParkedTank { line_key: &'a str },
    Exit { line_key: &'a str },
    SpilledBeside { line_key: &'a str },
    Ore,
}

#[test]
fn an_open_work_item_is_in_exactly_one_place() {
    let largest_size: LargestSize = LargestSize {
        line_count: 2,
        main_label_count: 2,
        client_count: 1,
        line_parts_choices: vec![LineParts::StepOnly, LineParts::EveryPart],
    };
    let place_labels: Vec<String> = [STEP_LABEL, EXIT_LABEL, STORAGE_LABEL, PARKED_LABEL]
        .map(str::to_string)
        .to_vec();
    let work_items: Vec<WorkItem> =
        every_small_work_item(&[largest_size.labels_deciding_the_line(), place_labels].concat());
    check_on_accepted_floor_configurations(
        "exactly one place",
        every_small_floor_configuration(&largest_size),
        |floor_configuration: &FloorConfiguration| {
            for work_item in &work_items {
                assert_in_exactly_one_place(floor_configuration, work_item);
            }
            work_items.len()
        },
    );
}

/// The work item is alone on the floor: an exit tells how many work items it took, not which.
fn assert_in_exactly_one_place(floor_configuration: &FloorConfiguration, work_item: &WorkItem) {
    let floor_snapshot: FloorSnapshot =
        floor_snapshot_of(floor_configuration, std::slice::from_ref(work_item));
    let places_on_floor: Vec<PlaceOnFloor> = places_on_floor(&floor_snapshot);
    assert_eq!(
        places_on_floor.len(),
        1,
        "the work item is not in exactly one place but in {places_on_floor:?}\n{}\n{}",
        readable_floor_configuration(floor_configuration),
        readable_work_item(work_item)
    );
}

/// Once per time a work item is shown; the snapshot is of a floor with a single one.
fn places_on_floor(floor_snapshot: &FloorSnapshot) -> Vec<PlaceOnFloor<'_>> {
    let mut places_on_floor: Vec<PlaceOnFloor> = vec![];
    for line_floor in &floor_snapshot.line_floors {
        let line_key: &str = &line_floor.key;
        for station_floor in &line_floor.station_floors {
            for _ in &station_floor.floor_work_items {
                places_on_floor.push(PlaceOnFloor::Station { line_key });
            }
        }
        if let Some(storage_floor) = &line_floor.storage_floor {
            for _ in &storage_floor.stored_work_items {
                places_on_floor.push(PlaceOnFloor::Storage { line_key });
            }
        }
        for parked_tank_floor in &line_floor.parked_tank_floors {
            for _ in &parked_tank_floor.stray_work_items {
                places_on_floor.push(PlaceOnFloor::ParkedTank { line_key });
            }
        }
        for exit_count in &line_floor.exit_counts {
            for _ in 0..exit_count.work_item_count {
                places_on_floor.push(PlaceOnFloor::Exit { line_key });
            }
        }
        for _ in &line_floor.spilled_work_items {
            places_on_floor.push(PlaceOnFloor::SpilledBeside { line_key });
        }
    }
    for ore_patch in &floor_snapshot.ore_patches {
        for _ in &ore_patch.ore_work_items {
            places_on_floor.push(PlaceOnFloor::Ore);
        }
    }
    places_on_floor
}
