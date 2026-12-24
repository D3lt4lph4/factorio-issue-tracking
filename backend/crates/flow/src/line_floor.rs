//! A line on the floor: its stations and everything that stands beside them.

pub mod exit_count;
pub mod floor_item;
pub mod item_age;
pub mod item_place;
pub mod item_priority;
pub mod item_schedule;
pub mod item_warnings;
pub mod parked_tank_floor;
pub mod silo;
pub mod station_floor;
pub mod station_load;
pub mod station_state;
pub mod storage_floor;
pub mod work_item_at_step;

use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::exit_count::{ExitCount, exit_counts};
use crate::line_floor::parked_tank_floor::{ParkedFloor, parked_tank_floors};
use crate::line_floor::silo::{Silo, silo};
use crate::line_floor::station_floor::{StationFloor, station_floors};
use crate::line_floor::storage_floor::{StorageFloor, storage_floor};
use crate::positioned_factory::PositionedFactory;
use crate::stray_item::{StrayItem, stray_items};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct LineFloor {
    pub key: String,
    /// One per step, in order.
    pub station_floors: Vec<StationFloor>,
    /// One per exit, in order.
    pub exit_counts: Vec<ExitCount>,
    /// Work items released at the end of this line; always 0 for a line that feeds another.
    pub released_work_item_count: u32,
    /// The rockets of this line, one per iteration, carrying the work items closed after a last step on this line.
    pub silo: Silo,
    /// Open work items that fell off this line (its category and none of its labels, or one of its labels without its
    /// category), the longest untouched first.
    pub spilled_items: Vec<StrayItem>,
    /// One per parked tank of this line, in order.
    pub parked_tank_floors: Vec<ParkedFloor>,
    /// Items not started, before the first station; `None` when the line has no storage.
    pub storage_floor: Option<StorageFloor>,
}

/// The lines on the floor, in the order of the configuration.
pub fn line_floors(positioned_factory: &PositionedFactory) -> Vec<LineFloor> {
    (0..positioned_factory.factory.lines.len())
        .map(|line_index| line_floor(positioned_factory, line_index))
        .collect()
}

fn line_floor(positioned_factory: &PositionedFactory, line_index: usize) -> LineFloor {
    LineFloor {
        key: positioned_factory.factory.lines[line_index].key.clone(),
        station_floors: station_floors(positioned_factory, line_index),
        exit_counts: exit_counts(positioned_factory, line_index),
        released_work_item_count: released_work_item_count(positioned_factory, line_index),
        silo: silo(positioned_factory, line_index),
        spilled_items: spilled_items(positioned_factory, line_index),
        parked_tank_floors: parked_tank_floors(positioned_factory, line_index),
        storage_floor: storage_floor(positioned_factory, line_index),
    }
}

fn released_work_item_count(positioned_factory: &PositionedFactory, line_index: usize) -> u32 {
    positioned_factory
        .positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            positioned_work_item.released_from_line_index == Some(line_index)
        })
        .count() as u32
}

fn spilled_items(positioned_factory: &PositionedFactory, line_index: usize) -> Vec<StrayItem> {
    stray_items(
        positioned_factory
            .positioned_work_items
            .iter()
            .filter(|positioned_work_item| {
                positioned_work_item.spilled_from_line_index == Some(line_index)
            })
            .map(|positioned_work_item| &positioned_work_item.work_item_with_history)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use crate::floor_snapshot_fixtures::{categorised, closed, ids, snapshot_of, spilled};
    use crate::test_fixtures::{by_email, december, support_belts, work_item};

    #[test]
    fn an_item_is_on_a_line_with_a_category_only_with_the_category_and_a_label_of_the_line() {
        let work_items = [
            work_item(1, &["dev::doing"]),
            work_item(2, &["dev::doing", "cat::dev"]),
            work_item(3, &["dev::backlog"]),
            work_item(4, &["dev::backlog", "cat::dev"]),
            // A line without a category: the step alone.
            work_item(5, &["ops::doing"]),
        ];
        let floor = snapshot_of(&categorised(), &work_items);
        assert_eq!(
            ids(&floor.line_floors[1].station_floors[0].floor_items),
            vec![2]
        );
        let storage = floor.line_floors[1].storage_floor.as_ref().unwrap();
        assert_eq!(
            (
                storage.work_item_count,
                storage.stored_items[0].work_item_id
            ),
            (1, 4)
        );
        assert_eq!(
            ids(&floor.line_floors[2].station_floors[0].floor_items),
            vec![5]
        );
        // Without the category they lie beside the line whose label they carry, and count as on no line.
        assert_eq!(spilled(&floor, 1), vec![1, 3]);
        assert!(floor.ore_patches.is_empty());
        assert_eq!(
            (floor.open_work_item_count, floor.off_floor_work_item_count),
            (5, 2)
        );
    }

    #[test]
    fn an_open_item_of_a_line_category_with_none_of_its_labels_is_spilled_beside_it() {
        let mut recent = work_item(1, &["cat::dev", "dev::stale"]);
        recent.updated_at = december(10);
        let mut old = work_item(2, &["cat::dev"]);
        old.updated_at = december(8);
        let work_items = [
            recent,
            old,
            // On the line: not spilled.
            work_item(3, &["cat::dev", "dev::doing"]),
            // Closed: never spilled.
            closed(4, &["cat::dev"], 8),
            // Two categories: the first line in file order.
            work_item(5, &["cat::dev", "cat::spec"]),
        ];
        let floor = snapshot_of(&categorised(), &work_items);
        assert_eq!(spilled(&floor, 0), vec![5]);
        // The longest untouched first.
        assert_eq!(spilled(&floor, 1), vec![2, 1]);
        assert!(spilled(&floor, 2).is_empty());
        assert!(floor.ore_patches.is_empty());
        assert_eq!(floor.off_floor_work_item_count, 3);
    }

    #[test]
    fn each_belt_of_a_shared_process_shows_only_the_work_items_it_takes() {
        let work_items = [
            work_item(1, &["cat::support", "support::doing", "Haropa"]),
            by_email(work_item(2, &["cat::support", "support::doing", "Haropa"])),
            work_item(3, &["cat::support", "support::doing"]),
            // In the storages, then spilled.
            by_email(work_item(4, &["cat::support", "support::new", "Haropa"])),
            work_item(5, &["cat::support", "support::new"]),
            work_item(6, &["cat::support", "Haropa"]),
            // Closed after its step: in the rocket of its belt.
            closed(7, &["cat::support", "support::doing", "Haropa"], 8),
        ];
        let floor = snapshot_of(&support_belts(), &work_items);
        let on_step = |line: usize| ids(&floor.line_floors[line].station_floors[0].floor_items);
        let stored = |line: usize| {
            floor.line_floors[line]
                .storage_floor
                .as_ref()
                .unwrap()
                .work_item_count
        };
        assert_eq!(
            (on_step(0), on_step(1), on_step(2)),
            (vec![2], vec![1], vec![3])
        );
        assert_eq!((stored(0), stored(1), stored(2)), (1, 0, 1));
        assert_eq!(spilled(&floor, 1), vec![6]);
        assert!(spilled(&floor, 0).is_empty() && spilled(&floor, 2).is_empty());
        let total = |line: usize| floor.line_floors[line].silo.closed_work_item_count;
        assert_eq!((total(0), total(1), total(2)), (0, 1, 0));
    }
}
