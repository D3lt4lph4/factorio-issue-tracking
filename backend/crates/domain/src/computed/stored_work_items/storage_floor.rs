//! The storage of a line on the floor: its fill against its capacity and its items in the order they should be started
//! (priority, then the longest stored). Stored items are not started: no age tone, no lateness in a step, no step requirement;
//! only the configured checks apply to them.

use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::line_plan::Line;
use crate::computed::floor_plan::storage_plan::Storage;
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::label::Label;
use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use crate::computed::stored_work_items::work_item_priority::work_item_priority;
use crate::computed::warnings_of_work_item::{WorkItemWarning, failed_check_warnings};
use crate::computed::working_time::working_days_between;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StorageFloor {
    pub name: String,
    pub label: Label,
    pub capacity: Option<u32>,
    /// How many items it holds.
    pub work_item_count: u32,
    /// It holds more than its capacity; never when no capacity is set.
    pub is_overflowing: bool,
    /// Highest priority first (items without a priority last), then the longest stored, then by work item id.
    pub stored_work_items: Vec<StoredWorkItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StoredWorkItem {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    /// Ids of the features the item belongs to; empty when none.
    #[ts(type = "Array<number>")]
    pub feature_ids: Vec<i64>,
    /// The key of the client the item belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client_key: Option<String>,
    /// From the priority label; a lower number comes first. `None` without one.
    pub priority: Option<u32>,
    /// Working days since the item entered the storage.
    pub days_in_storage: f64,
    /// Only failed checks.
    pub work_item_warnings: Vec<WorkItemWarning>,
}

/// A work item waiting in a storage since `entered_at`.
struct WorkItemInStorage<'a> {
    work_item_with_history: &'a WorkItemWithHistory<'a>,
    entered_at: DateTime<Utc>,
}

/// `None` when the line has no storage.
pub fn storage_floor(
    positioned_floor: &PositionedFloor,
    line_index: usize,
) -> Option<StorageFloor> {
    let storage: &Storage = positioned_floor.floor_configuration.lines[line_index]
        .storage
        .as_ref()?;
    let stored_work_items: Vec<StoredWorkItem> =
        stored_work_items(positioned_floor, line_index, storage);
    let stored_work_item_count: u32 = stored_work_items.len() as u32;
    Some(StorageFloor {
        name: storage.name.clone(),
        label: storage.label.clone(),
        capacity: storage.capacity,
        work_item_count: stored_work_item_count,
        is_overflowing: storage
            .capacity
            .is_some_and(|capacity: u32| stored_work_item_count > capacity),
        stored_work_items,
    })
}

/// How many open work items wait in the storage of the line; 0 when it has none.
pub fn stored_work_item_count(positioned_floor: &PositionedFloor, line_index: usize) -> usize {
    work_items_in_storage(positioned_floor, line_index).count()
}

fn work_items_in_storage<'a>(
    positioned_floor: &'a PositionedFloor,
    line_index: usize,
) -> impl Iterator<Item = WorkItemInStorage<'a>> {
    positioned_floor.positioned_work_items.iter().filter_map(
        move |positioned_work_item: &PositionedWorkItem<'_>| match positioned_work_item
            .open_work_item_position()
        {
            Some(&WorkItemPosition::InStorage {
                line_index: storage_line_index,
                entered_at,
            }) if storage_line_index == line_index => Some(WorkItemInStorage {
                work_item_with_history: &positioned_work_item.work_item_with_history,
                entered_at,
            }),
            _ => None,
        },
    )
}

/// In the order they should be started.
fn stored_work_items(
    positioned_floor: &PositionedFloor,
    line_index: usize,
    storage: &Storage,
) -> Vec<StoredWorkItem> {
    let line: &Line = &positioned_floor.floor_configuration.lines[line_index];
    let priority_of = |stored_work_item: &WorkItemInStorage| {
        work_item_priority(
            stored_work_item.work_item_with_history.work_item,
            &storage.priority_prefix,
        )
    };
    let mut work_items_in_storage: Vec<WorkItemInStorage> =
        work_items_in_storage(positioned_floor, line_index).collect();
    work_items_in_storage.sort_by_cached_key(|stored_work_item: &WorkItemInStorage<'_>| {
        let priority: Option<u32> = priority_of(stored_work_item);
        (
            priority.is_none(),
            priority,
            stored_work_item.entered_at,
            stored_work_item.work_item_with_history.work_item.id,
        )
    });
    work_items_in_storage
        .into_iter()
        .map(|stored_work_item: WorkItemInStorage<'_>| {
            let work_item: &WorkItem = stored_work_item.work_item_with_history.work_item;
            StoredWorkItem {
                work_item_id: work_item.id,
                iid: work_item.iid,
                project_path: work_item.project_path.clone(),
                title: work_item.title.clone(),
                web_url: work_item.web_url.clone(),
                assignees: work_item.assignees.clone(),
                feature_ids: stored_work_item.work_item_with_history.feature_ids.clone(),
                client_key: stored_work_item
                    .work_item_with_history
                    .client_key
                    .map(str::to_string),
                priority: priority_of(&stored_work_item),
                days_in_storage: working_days_between(
                    stored_work_item.entered_at,
                    positioned_floor.snapshot_period.now,
                ),
                work_item_warnings: failed_check_warnings(
                    &positioned_floor.compiled_checks,
                    &line.key,
                    work_item,
                ),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::synced_work_item::label_change::LabelChange;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::floor_plan::FloorConfiguration;
    use crate::computed::floor_plan::line_plan::Line;
    use crate::computed::served_floor::floor_snapshot::FloorSnapshot;
    use crate::computed::served_floor::line_floor::LineFloor;
    use crate::computed::served_floor::snapshot_period::SnapshotPeriod;
    use crate::computed::stations::station_state::StationState;
    use crate::computed::synced_floor::SyncedFloor;
    use crate::test_fixtures::*;

    /// The line `dev` with one step and, for now, no storage.
    fn dev_line() -> Line {
        line("dev").with_step(step("dev::doing"))
    }

    /// One line, whose storage `dev::backlog` has no capacity.
    fn floor_configuration_with_storage() -> FloorConfiguration {
        floor_configuration(vec![dev_line().with_storage("dev::backlog")])
    }

    /// The storage of the line `dev`, on Friday 11 December.
    fn storage_floor_of_dev(
        floor_configuration: &FloorConfiguration,
        synced_floor: &SyncedFloor,
    ) -> StorageFloor {
        let snapshot_period: SnapshotPeriod = everything_until(december(11));
        let positioned_floor: PositionedFloor<'_> =
            positioned_floor(floor_configuration, synced_floor, &snapshot_period);
        let dev_line_index: usize = line_in(floor_configuration, "dev").line_index;
        storage_floor(&positioned_floor, dev_line_index).unwrap()
    }

    const PRIORITY_1_ID: i64 = 3;
    const PRIORITY_2_STORED_FIRST_ID: i64 = 4;
    const PRIORITY_2_STORED_LAST_ID: i64 = 2;
    const UNPRIORITISED_STORED_FIRST_ID: i64 = 5;
    const UNPRIORITISED_STORED_LAST_ID: i64 = 1;

    fn storage_floor_with_priorities() -> StorageFloor {
        let stored_since: fn(i64, DateTime<Utc>) -> LabelChange =
            |work_item_id: i64, entered_at: DateTime<Utc>| -> LabelChange {
                added(work_item_id, "dev::backlog", entered_at)
            };
        let synced_floor: SyncedFloor = SyncedFloor {
            label_changes: vec![
                stored_since(UNPRIORITISED_STORED_LAST_ID, december(9)),
                stored_since(PRIORITY_2_STORED_LAST_ID, december(10)),
                stored_since(PRIORITY_1_ID, december(10)),
                stored_since(PRIORITY_2_STORED_FIRST_ID, december(8)),
                stored_since(UNPRIORITISED_STORED_FIRST_ID, december(8)),
            ],
            ..synced_floor_of(&[
                work_item(UNPRIORITISED_STORED_LAST_ID).labelled(&["cat::dev", "dev::backlog"]),
                work_item(PRIORITY_2_STORED_LAST_ID).labelled(&[
                    "cat::dev",
                    "dev::backlog",
                    "priority::2",
                ]),
                work_item(PRIORITY_1_ID).labelled(&["cat::dev", "dev::backlog", "priority::1"]),
                work_item(PRIORITY_2_STORED_FIRST_ID).labelled(&[
                    "cat::dev",
                    "dev::backlog",
                    "priority::2",
                ]),
                work_item(UNPRIORITISED_STORED_FIRST_ID).labelled(&["cat::dev", "dev::backlog"]),
            ])
        };
        storage_floor_of_dev(&floor_configuration_with_storage(), &synced_floor)
    }

    #[test]
    fn stored_work_items_are_listed_by_priority_then_longest_stored_with_unprioritised_last() {
        assert_eq!(
            work_item_ids(&storage_floor_with_priorities().stored_work_items),
            vec![
                PRIORITY_1_ID,
                PRIORITY_2_STORED_FIRST_ID,
                PRIORITY_2_STORED_LAST_ID,
                UNPRIORITISED_STORED_FIRST_ID,
                UNPRIORITISED_STORED_LAST_ID
            ]
        );
    }

    #[test]
    fn a_stored_work_item_tells_its_priority() {
        let stored_work_item: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::backlog", "priority::1"]);
        let storage_floor: StorageFloor = storage_floor_of_dev(
            &floor_configuration_with_storage(),
            &synced_floor_of(&[stored_work_item]),
        );
        assert_eq!(storage_floor.stored_work_items[0].priority, Some(1));
    }

    #[test]
    fn a_stored_work_item_tells_its_working_days_in_the_storage() {
        let stored_work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::backlog"]);
        let label_change_on_tuesday: LabelChange =
            added(stored_work_item.id, "dev::backlog", december(8));
        let storage_floor_on_friday: StorageFloor = storage_floor_of_dev(
            &floor_configuration_with_storage(),
            &SyncedFloor {
                label_changes: vec![label_change_on_tuesday],
                ..synced_floor_of(&[stored_work_item])
            },
        );
        assert_eq!(
            storage_floor_on_friday.stored_work_items[0].days_in_storage,
            3.0
        );
    }

    /// Whether the storage of that line overflows while it holds two work items.
    fn overflows_with_two_work_items(line: Line) -> bool {
        let synced_floor_with_two_stored: SyncedFloor = synced_floor_of(&[
            any_work_item().labelled(&["cat::dev", "dev::backlog"]),
            any_work_item().labelled(&["cat::dev", "dev::backlog"]),
        ]);
        storage_floor_of_dev(
            &floor_configuration(vec![line]),
            &synced_floor_with_two_stored,
        )
        .is_overflowing
    }

    #[test]
    fn a_storage_overflows_only_above_its_capacity() {
        assert!(overflows_with_two_work_items(
            dev_line().with_storage_of_capacity("dev::backlog", 1)
        ));
        assert!(!overflows_with_two_work_items(
            dev_line().with_storage_of_capacity("dev::backlog", 2)
        ));
    }

    #[test]
    fn a_storage_without_a_capacity_never_overflows() {
        assert!(!overflows_with_two_work_items(
            dev_line().with_storage("dev::backlog")
        ));
    }

    #[test]
    fn a_storage_counts_its_work_items() {
        assert_eq!(storage_floor_with_priorities().work_item_count, 5);
    }

    #[test]
    fn a_stored_work_item_is_warned_about_failed_checks_but_not_about_a_missing_due_date() {
        let floor_configuration: FloorConfiguration = FloorConfiguration {
            checks: vec![check("Task").matching("TASK")],
            ..floor_configuration_with_storage()
        };
        let stored_work_item: WorkItem = any_work_item()
            .labelled(&["cat::dev", "dev::backlog"])
            .without_due_date();
        let storage_floor: StorageFloor =
            storage_floor_of_dev(&floor_configuration, &synced_floor_of(&[stored_work_item]));
        assert_eq!(
            storage_floor.stored_work_items[0].work_item_warnings,
            vec![WorkItemWarning::CheckFailed {
                check_name: "Task".to_string()
            }]
        );
    }

    /// The line `dev`, whose only work item was closed in its storage.
    fn dev_floor_with_a_work_item_closed_in_the_storage() -> LineFloor {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &synced_floor_of(&[any_work_item()
                .labelled(&["cat::dev", "dev::backlog"])
                .closed_on(december(8))]),
        );
        line_floor_of(&floor_snapshot, "dev").clone()
    }

    #[test]
    fn a_closed_work_item_is_not_in_the_storage() {
        let dev_line_floor: LineFloor = dev_floor_with_a_work_item_closed_in_the_storage();
        assert_eq!(dev_line_floor.storage_floor.unwrap().work_item_count, 0);
    }

    #[test]
    fn the_station_after_a_storage_of_closed_work_items_only_is_starved() {
        let dev_line_floor: LineFloor = dev_floor_with_a_work_item_closed_in_the_storage();
        assert_eq!(
            station_at(&dev_line_floor, "dev::doing").station_state,
            StationState::Starved
        );
    }
}
