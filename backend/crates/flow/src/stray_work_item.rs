//! An open work item at no station and in no storage, as the floor lists it: spilled beside a line, set aside in a parked tank, or
//! in an ore patch.

use chrono::{DateTime, Utc};
use factory_domain::label::Label;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::work_item_with_history::WorkItemWithHistory;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StrayWorkItem {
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
    /// All the labels of the item, to tell why it is where it is.
    pub labels: Vec<Label>,
    /// When the item was last touched in GitLab.
    #[ts(type = "string")]
    pub updated_at: DateTime<Utc>,
}

/// The longest untouched first.
pub fn stray_work_items(
    mut work_items_with_history: Vec<&WorkItemWithHistory>,
) -> Vec<StrayWorkItem> {
    work_items_with_history.sort_by_key(|work_item_with_history| {
        let work_item: &WorkItem = work_item_with_history.work_item;
        (work_item.updated_at, work_item.id)
    });
    work_items_with_history
        .into_iter()
        .map(stray_work_item)
        .collect()
}

fn stray_work_item(work_item_with_history: &WorkItemWithHistory) -> StrayWorkItem {
    let work_item: &WorkItem = work_item_with_history.work_item;
    StrayWorkItem {
        work_item_id: work_item.id,
        iid: work_item.iid,
        project_path: work_item.project_path.clone(),
        title: work_item.title.clone(),
        web_url: work_item.web_url.clone(),
        assignees: work_item.assignees.clone(),
        feature_ids: work_item_with_history.feature_ids.clone(),
        client_key: work_item_with_history.client_key.map(str::to_string),
        labels: work_item.labels.clone(),
        updated_at: work_item.updated_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::FloorSnapshot;
    use crate::line_floor::LineFloor;
    use crate::test_fixtures::*;
    use factory_domain::feature::Feature;
    use factory_domain::synced_floor::SyncedFloor;
    use factory_domain::work_item::WorkItem;

    #[test]
    fn the_longest_untouched_comes_first() {
        let recent_work_item: WorkItem = work_item(1)
            .labelled(&["cat::dev"])
            .last_touched_on(december(10));
        let old_work_item: WorkItem = work_item(2)
            .labelled(&["cat::dev"])
            .last_touched_on(december(8));
        let stray_work_items: Vec<StrayWorkItem> = stray_work_items(vec![
            &without_history(&recent_work_item),
            &without_history(&old_work_item),
        ]);
        assert_eq!(work_item_ids(&stray_work_items), vec![2, 1]);
        assert_eq!(stray_work_items[0].labels, vec![Label::from("cat::dev")]);
        assert_eq!(stray_work_items[0].updated_at, december(8));
    }

    /// Two parked work items, two spilled ones and two of the ore; the first of each belongs to feature 7.
    fn floor_with_strays_of_a_feature() -> FloorSnapshot {
        let feature: Feature = feature(7);
        floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &SyncedFloor {
                feature_memberships: feature.memberships_of(&[1, 2, 3]),
                features: vec![feature],
                ..synced_work_items(&[
                    work_item(1).labelled(&["cat::dev", "dev::stale"]),
                    work_item(2).labelled(&["cat::dev"]),
                    work_item(3).labelled(&["cat::support"]),
                    work_item(4).labelled(&["cat::dev", "dev::stale"]),
                    work_item(5).labelled(&["cat::dev"]),
                    work_item(6).labelled(&["cat::support"]),
                ])
            },
        )
    }

    #[test]
    fn a_parked_spilled_or_ore_work_item_lists_the_features_it_belongs_to() {
        let floor_snapshot: FloorSnapshot = floor_with_strays_of_a_feature();
        let ids_and_feature_ids = |stray_work_items: &[StrayWorkItem]| -> Vec<(i64, Vec<i64>)> {
            stray_work_items
                .iter()
                .map(|stray_work_item| {
                    (
                        stray_work_item.work_item_id,
                        stray_work_item.feature_ids.clone(),
                    )
                })
                .collect()
        };
        let dev_floor: &LineFloor = &floor_snapshot.line_floors[1];
        assert_eq!(
            ids_and_feature_ids(&dev_floor.parked_tank_floors[0].stray_work_items),
            vec![(1, vec![7]), (4, vec![])]
        );
        assert_eq!(
            ids_and_feature_ids(&dev_floor.spilled_work_items),
            vec![(2, vec![7]), (5, vec![])]
        );
        assert_eq!(
            ids_and_feature_ids(&floor_snapshot.ore_patches[0].stray_work_items),
            vec![(3, vec![7]), (6, vec![])]
        );
    }
}
