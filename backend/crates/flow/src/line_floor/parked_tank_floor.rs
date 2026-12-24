//! The parked tanks of a line with the open work items set aside in each.

use serde::Serialize;
use ts_rs::TS;

use crate::item_position::ItemPosition;
use crate::positioned_factory::PositionedFactory;
use crate::stray_item::{StrayItem, stray_items};

/// A parked tank of a line and the open work items set aside in it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ParkedFloor {
    pub name: String,
    pub label: String,
    /// The longest untouched first.
    pub stray_items: Vec<StrayItem>,
}

/// One per parked tank of the line, in the order of the configuration.
pub fn parked_tank_floors(
    positioned_factory: &PositionedFactory,
    line_index: usize,
) -> Vec<ParkedFloor> {
    positioned_factory.factory.lines[line_index]
        .parked
        .iter()
        .enumerate()
        .map(|(parked_tank_index, parked_tank)| {
            let in_this_tank = ItemPosition::Parked {
                line_index,
                parked_tank_index,
            };
            ParkedFloor {
                name: parked_tank.name.clone(),
                label: parked_tank.label.clone(),
                stray_items: stray_items(
                    positioned_factory
                        .positioned_work_items
                        .iter()
                        .filter(|positioned_work_item| {
                            positioned_work_item.open_item_position() == Some(in_this_tank)
                        })
                        .map(|positioned_work_item| &positioned_work_item.work_item_with_history)
                        .collect(),
                ),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::floor_snapshot::FloorSnapshot;
    use crate::floor_snapshot_fixtures::{closed, ids, parking, snapshot_of, spilled};
    use crate::test_fixtures::{december, work_item};

    /// The ids in each parked tank of the line, in order.
    fn parked(floor: &FloorSnapshot, line: usize) -> Vec<Vec<i64>> {
        floor.line_floors[line]
            .parked_tank_floors
            .iter()
            .map(|tank| {
                tank.stray_items
                    .iter()
                    .map(|stray_item| stray_item.work_item_id)
                    .collect()
            })
            .collect()
    }

    #[test]
    fn each_parked_tank_lists_its_own_items_and_the_total_counts_them_all() {
        let mut touched_last = work_item(1, &["cat::dev", "waiting::client"]);
        touched_last.updated_at = december(10);
        let work_items = [
            touched_last,
            work_item(2, &["cat::dev", "waiting::client"]),
            work_item(3, &["cat::dev", "dev::stale"]),
            // Both labels: in the first tank only.
            work_item(4, &["cat::dev", "waiting::client", "dev::stale"]),
        ];
        let floor = snapshot_of(&parking(), &work_items);
        assert_eq!(parked(&floor, 1), vec![vec![3, 4], vec![2, 1]]);
        let tanks = &floor.line_floors[1].parked_tank_floors;
        assert_eq!(
            (tanks[0].label.as_str(), tanks[1].label.as_str()),
            ("dev::stale", "waiting::client")
        );
        assert_eq!(
            (
                floor.open_work_item_count,
                floor.parked_work_item_count,
                floor.off_floor_work_item_count
            ),
            (4, 4, 0)
        );
    }

    #[test]
    fn the_open_items_set_aside_are_in_the_parked_tank_of_their_line_and_nowhere_else() {
        let mut touched_last = work_item(1, &["cat::dev", "dev::stale"]);
        touched_last.updated_at = december(10);
        let work_items = [
            touched_last,
            // Parked although it carries a step label, then a storage label.
            work_item(2, &["cat::dev", "dev::stale", "dev::doing"]),
            work_item(3, &["cat::dev", "dev::stale", "dev::backlog"]),
            // Without the category: spilled beside the line.
            work_item(4, &["dev::stale"]),
            // Closed: not parked.
            closed(5, &["cat::dev", "dev::stale"], 8),
            work_item(6, &["cat::dev", "dev::doing"]),
        ];
        let floor = snapshot_of(&parking(), &work_items);
        assert_eq!(parked(&floor, 1), vec![vec![2, 3, 1], vec![]]);
        assert!(parked(&floor, 0).is_empty() && parked(&floor, 2).is_empty());
        assert_eq!(spilled(&floor, 1), vec![4]);
        assert_eq!(
            ids(&floor.line_floors[1].station_floors[0].floor_items),
            vec![6]
        );
        assert_eq!(
            floor.line_floors[1]
                .storage_floor
                .as_ref()
                .unwrap()
                .work_item_count,
            0
        );
    }
}
