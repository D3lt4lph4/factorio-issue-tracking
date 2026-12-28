//! An open work item at no station and in no storage, as the floor lists it: spilled beside the line that holds it, set aside in a
//! parked tank, or in an ore patch.

use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::label::Label;
use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;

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
pub fn stray_work_items(work_items_with_history: Vec<&WorkItemWithHistory>) -> Vec<StrayWorkItem> {
    let mut stray_work_items: Vec<StrayWorkItem> = work_items_with_history
        .into_iter()
        .map(stray_work_item)
        .collect();
    stray_work_items.sort_by_key(longest_untouched_first);
    stray_work_items
}

/// To sort strays by: when they were last touched, then their id.
pub fn longest_untouched_first(stray_work_item: &StrayWorkItem) -> (DateTime<Utc>, i64) {
    (stray_work_item.updated_at, stray_work_item.work_item_id)
}

pub fn stray_work_item(work_item_with_history: &WorkItemWithHistory) -> StrayWorkItem {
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
    use crate::aggregates::feature::Feature;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::ore_patches::ore_work_item::OreWorkItem;
    use crate::computed::served_floor::floor_snapshot::FloorSnapshot;
    use crate::computed::served_floor::parked_tank_floor::ParkedFloor;
    use crate::computed::synced_floor::SyncedFloor;
    use crate::test_fixtures::*;

    #[test]
    fn the_longest_untouched_comes_first() {
        let work_item_touched_last: WorkItem = any_work_item().last_touched_on(december(10));
        let longest_untouched_work_item: WorkItem = any_work_item().last_touched_on(december(8));
        let stray_work_items: Vec<StrayWorkItem> = stray_work_items(vec![
            &without_history(&work_item_touched_last),
            &without_history(&longest_untouched_work_item),
        ]);
        assert_eq!(
            work_item_ids(&stray_work_items),
            vec![longest_untouched_work_item.id, work_item_touched_last.id]
        );
    }

    #[test]
    fn a_stray_work_item_tells_all_its_labels() {
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", "kind::bug"]);
        assert_eq!(
            stray_work_item(&without_history(&work_item)).labels,
            vec![Label::from("cat::dev"), Label::from("kind::bug")]
        );
    }

    #[test]
    fn a_stray_work_item_tells_when_it_was_last_touched() {
        let work_item: WorkItem = any_work_item().last_touched_on(december(8));
        assert_eq!(
            stray_work_item(&without_history(&work_item)).updated_at,
            december(8)
        );
    }

    const FEATURE_ID: i64 = 7;
    const PARKED_OF_FEATURE_ID: i64 = 1;
    const SPILLED_OF_FEATURE_ID: i64 = 2;
    const ORE_OF_FEATURE_ID: i64 = 3;
    const PARKED_OF_NO_FEATURE_ID: i64 = 4;
    const SPILLED_OF_NO_FEATURE_ID: i64 = 5;
    const ORE_OF_NO_FEATURE_ID: i64 = 6;

    /// Two work items parked on `dev`, two spilled beside it and two of the ore: one of each belongs to a feature.
    fn floor_with_strays_of_a_feature() -> FloorSnapshot {
        let feature: Feature = feature(FEATURE_ID);
        floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &SyncedFloor {
                feature_memberships: feature.memberships_of(&[
                    PARKED_OF_FEATURE_ID,
                    SPILLED_OF_FEATURE_ID,
                    ORE_OF_FEATURE_ID,
                ]),
                features: vec![feature],
                ..synced_floor_of(&[
                    work_item(PARKED_OF_FEATURE_ID).labelled(&["cat::dev", "dev::stale"]),
                    work_item(SPILLED_OF_FEATURE_ID).labelled(&["cat::dev"]),
                    work_item(ORE_OF_FEATURE_ID).labelled(&["cat::support"]),
                    work_item(PARKED_OF_NO_FEATURE_ID).labelled(&["cat::dev", "dev::stale"]),
                    work_item(SPILLED_OF_NO_FEATURE_ID).labelled(&["cat::dev"]),
                    work_item(ORE_OF_NO_FEATURE_ID).labelled(&["cat::support"]),
                ])
            },
        )
    }

    /// The id of each work item with those of its features.
    fn ids_and_feature_ids(stray_work_items: &[StrayWorkItem]) -> Vec<(i64, Vec<i64>)> {
        stray_work_items
            .iter()
            .map(|stray_work_item: &StrayWorkItem| {
                (
                    stray_work_item.work_item_id,
                    stray_work_item.feature_ids.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn a_parked_work_item_lists_the_features_it_belongs_to() {
        let floor_snapshot: FloorSnapshot = floor_with_strays_of_a_feature();
        let stale_parked_floor: &ParkedFloor =
            &line_floor_of(&floor_snapshot, "dev").parked_tank_floors[0];
        assert_eq!(
            ids_and_feature_ids(&stale_parked_floor.stray_work_items),
            vec![
                (PARKED_OF_FEATURE_ID, vec![FEATURE_ID]),
                (PARKED_OF_NO_FEATURE_ID, vec![])
            ]
        );
    }

    #[test]
    fn a_spilled_work_item_lists_the_features_it_belongs_to() {
        let floor_snapshot: FloorSnapshot = floor_with_strays_of_a_feature();
        assert_eq!(
            ids_and_feature_ids(&line_floor_of(&floor_snapshot, "dev").spilled_work_items),
            vec![
                (SPILLED_OF_FEATURE_ID, vec![FEATURE_ID]),
                (SPILLED_OF_NO_FEATURE_ID, vec![])
            ]
        );
    }

    #[test]
    fn a_work_item_of_the_ore_lists_the_features_it_belongs_to() {
        let floor_snapshot: FloorSnapshot = floor_with_strays_of_a_feature();
        let stray_work_items_of_ore: Vec<StrayWorkItem> = floor_snapshot.ore_patches[0]
            .ore_work_items
            .iter()
            .map(|ore_work_item: &OreWorkItem| ore_work_item.stray_work_item.clone())
            .collect();
        assert_eq!(
            ids_and_feature_ids(&stray_work_items_of_ore),
            vec![
                (ORE_OF_FEATURE_ID, vec![FEATURE_ID]),
                (ORE_OF_NO_FEATURE_ID, vec![])
            ]
        );
    }
}
