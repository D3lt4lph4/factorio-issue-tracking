//! The storage of a line on the floor: its fill against its capacity and its items in the order they should be started
//! (priority, then the longest stored). Stored items are not started: no age tone, no lateness in a step, no step requirement;
//! only the configured checks apply to them.

use chrono::{DateTime, Utc};
use factory_domain::storage::Storage;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::compiled_checks::CompiledChecks;
use crate::item_priority::item_priority;
use crate::item_warnings::ItemWarning;
use crate::missing_category::missing_category;
use crate::time_in_step::days_in_step;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StorageFloor {
    pub name: String,
    pub label: String,
    pub capacity: Option<u32>,
    /// How many items it holds.
    pub count: u32,
    /// It holds more than its capacity; never when no capacity is set.
    pub overflowing: bool,
    /// Highest priority first (items without a priority last), then the longest stored, then by work item id.
    pub items: Vec<StoredItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StoredItem {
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
    pub features: Vec<i64>,
    /// From the priority label; a lower number comes first. `None` without one.
    pub priority: Option<u32>,
    /// Working days since the item entered the storage.
    pub days_in_storage: f64,
    /// Only failed checks and a missing category.
    pub warnings: Vec<ItemWarning>,
}

/// One item of the storage before it is ordered.
pub struct Stored<'a> {
    pub item: &'a WorkItem,
    pub entered_at: DateTime<Utc>,
    /// Ids of the features the item belongs to.
    pub features: &'a [i64],
}

pub fn storage_floor(
    storage: &Storage,
    line_key: &str,
    category: Option<&str>,
    stored: Vec<Stored>,
    checks: &CompiledChecks,
    now: DateTime<Utc>,
) -> StorageFloor {
    let mut items: Vec<(DateTime<Utc>, StoredItem)> = stored
        .into_iter()
        .map(|entry| {
            let item = entry.item;
            (
                entry.entered_at,
                StoredItem {
                    work_item_id: item.id,
                    iid: item.iid,
                    project_path: item.project_path.clone(),
                    title: item.title.clone(),
                    web_url: item.web_url.clone(),
                    assignees: item.assignees.clone(),
                    features: entry.features.to_vec(),
                    priority: item_priority(item, &storage.priority_prefix),
                    days_in_storage: days_in_step(entry.entered_at, now),
                    warnings: checks
                        .failed_by(line_key, item)
                        .map(|check| ItemWarning::CheckFailed {
                            check: check.to_string(),
                        })
                        .chain(missing_category(item, category))
                        .collect(),
                },
            )
        })
        .collect();
    items.sort_by_key(|(entered_at, item)| {
        (
            item.priority.is_none(),
            item.priority,
            *entered_at,
            item.work_item_id,
        )
    });
    let count = items.len() as u32;
    StorageFloor {
        name: storage.name.clone(),
        label: storage.label.clone(),
        capacity: storage.capacity,
        count,
        overflowing: storage.capacity.is_some_and(|capacity| count > capacity),
        items: items.into_iter().map(|(_, item)| item).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{at, check, work_item};

    fn storage(capacity: Option<u32>) -> Storage {
        Storage {
            name: "Backlog".to_string(),
            label: "dev::backlog".to_string(),
            capacity,
            priority_prefix: "priority::".to_string(),
        }
    }

    fn stored(item: &WorkItem, day: u32) -> Stored<'_> {
        Stored {
            item,
            entered_at: at(day, 0),
            features: &[],
        }
    }

    #[test]
    fn ordered_by_priority_then_longest_stored_with_unprioritised_last() {
        let items = [
            work_item(1, &["dev::backlog"]),
            work_item(2, &["dev::backlog", "priority::2"]),
            work_item(3, &["dev::backlog", "priority::1"]),
            work_item(4, &["dev::backlog", "priority::2"]),
            work_item(5, &["dev::backlog"]),
        ];
        let floor = storage_floor(
            &storage(None),
            "dev",
            None,
            vec![
                stored(&items[0], 9),
                stored(&items[1], 10),
                stored(&items[2], 10),
                stored(&items[3], 8),
                stored(&items[4], 8),
            ],
            &CompiledChecks::new(&[]),
            at(11, 0),
        );
        let order: Vec<i64> = floor.items.iter().map(|item| item.work_item_id).collect();
        assert_eq!(order, vec![3, 4, 2, 5, 1]);
        assert_eq!(floor.items[0].priority, Some(1));
        assert_eq!(floor.items[1].days_in_storage, 3.0);
        assert_eq!(floor.count, 5);
        assert!(!floor.overflowing);
    }

    #[test]
    fn overflowing_only_above_the_capacity() {
        let items = [work_item(1, &[]), work_item(2, &[])];
        let fill = |capacity| {
            storage_floor(
                &storage(capacity),
                "dev",
                None,
                items.iter().map(|item| stored(item, 8)).collect(),
                &CompiledChecks::new(&[]),
                at(11, 0),
            )
            .overflowing
        };
        assert!(fill(Some(1)));
        assert!(!fill(Some(2)));
        assert!(!fill(None));
    }

    #[test]
    fn a_stored_item_without_the_category_of_its_line_is_warned() {
        let bare = work_item(1, &["dev::backlog"]);
        let labelled = work_item(2, &["dev::backlog", "cat::dev"]);
        let floor = storage_floor(
            &storage(None),
            "dev",
            Some("cat::dev"),
            vec![stored(&bare, 8), stored(&labelled, 9)],
            &CompiledChecks::new(&[]),
            at(11, 0),
        );
        assert_eq!(
            floor.items[0].warnings,
            vec![ItemWarning::NoCategory {
                label: "cat::dev".to_string()
            }]
        );
        assert!(floor.items[1].warnings.is_empty());
    }

    #[test]
    fn only_checks_warn_not_a_missing_due_date() {
        let mut item = work_item(1, &["dev::backlog"]);
        item.due_date = None;
        let floor = storage_floor(
            &storage(None),
            "dev",
            None,
            vec![stored(&item, 8)],
            &CompiledChecks::new(&[check("Task", "all", "TASK")]),
            at(11, 0),
        );
        assert_eq!(
            floor.items[0].warnings,
            vec![ItemWarning::CheckFailed {
                check: "Task".to_string()
            }]
        );
    }
}
