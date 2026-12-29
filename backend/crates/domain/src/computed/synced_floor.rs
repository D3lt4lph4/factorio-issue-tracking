//! Everything copied from GitLab, as flat lists: what the synced work items hold, each thing with the id of its work item.
//! The rules of the floor read the copy through these lists.

pub mod feature_membership_of_work_item;
pub mod label_change_of_work_item;
pub mod merge_request_of_work_item;

use crate::aggregates::feature::Feature;
use crate::aggregates::synced_work_item::SyncedWorkItem;
use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;
use crate::computed::synced_floor::label_change_of_work_item::LabelChangeOfWorkItem;
use crate::computed::synced_floor::merge_request_of_work_item::MergeRequestOfWorkItem;

/// Everything last synced from GitLab: the work items of the floor and what goes with them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SyncedFloor {
    pub work_items: Vec<WorkItem>,
    pub label_changes: Vec<LabelChangeOfWorkItem>,
    pub merge_requests: Vec<MergeRequestOfWorkItem>,
    pub features: Vec<Feature>,
    pub feature_memberships: Vec<FeatureMembershipOfWorkItem>,
}

/// The things of one work item follow each other, in the order in which it holds them.
pub fn synced_floor(synced_work_items: Vec<SyncedWorkItem>, features: Vec<Feature>) -> SyncedFloor {
    let mut synced_floor: SyncedFloor = SyncedFloor {
        features,
        ..SyncedFloor::default()
    };
    for synced_work_item in synced_work_items {
        let work_item_id: i64 = synced_work_item.work_item.id;
        synced_floor.work_items.push(synced_work_item.work_item);
        synced_floor
            .label_changes
            .extend(
                synced_work_item
                    .label_changes
                    .into_iter()
                    .map(|label_change: LabelChange| LabelChangeOfWorkItem {
                        work_item_id,
                        label_change,
                    }),
            );
        synced_floor
            .merge_requests
            .extend(synced_work_item.merge_requests.into_iter().map(
                |merge_request: MergeRequest| MergeRequestOfWorkItem {
                    work_item_id,
                    merge_request,
                },
            ));
        synced_floor.feature_memberships.extend(
            synced_work_item.feature_memberships.into_iter().map(
                |feature_membership: FeatureMembership| FeatureMembershipOfWorkItem {
                    work_item_id,
                    feature_membership,
                },
            ),
        );
    }
    synced_floor
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    const FIRST_WORK_ITEM_ID: i64 = 1;
    const SECOND_WORK_ITEM_ID: i64 = 2;

    /// Two work items that hold the same things, and the feature they belong to.
    fn floor_of_two_alike() -> SyncedFloor {
        let shared_merge_request: MergeRequest = merge_request_in("api");
        let synced_work_items: Vec<SyncedWorkItem> = [FIRST_WORK_ITEM_ID, SECOND_WORK_ITEM_ID]
            .map(|work_item_id: i64| SyncedWorkItem {
                work_item: work_item(work_item_id),
                label_changes: vec![added("dev::doing", december(8))],
                merge_requests: vec![shared_merge_request.clone()],
                feature_memberships: vec![FeatureMembership {
                    feature_id: "41".to_string(),
                }],
            })
            .to_vec();
        synced_floor(synced_work_items, vec![feature("41")])
    }

    const BOTH_WORK_ITEM_IDS: [i64; 2] = [FIRST_WORK_ITEM_ID, SECOND_WORK_ITEM_ID];

    #[test]
    fn each_label_change_comes_with_the_id_of_the_work_item_that_holds_it() {
        let work_item_ids: Vec<i64> = floor_of_two_alike()
            .label_changes
            .iter()
            .map(|label_change: &LabelChangeOfWorkItem| label_change.work_item_id)
            .collect();
        assert_eq!(work_item_ids, BOTH_WORK_ITEM_IDS);
    }

    #[test]
    fn a_merge_request_held_by_two_work_items_comes_once_for_each() {
        let work_item_ids: Vec<i64> = floor_of_two_alike()
            .merge_requests
            .iter()
            .map(|merge_request: &MergeRequestOfWorkItem| merge_request.work_item_id)
            .collect();
        assert_eq!(work_item_ids, BOTH_WORK_ITEM_IDS);
    }

    #[test]
    fn each_feature_membership_comes_with_the_id_of_the_work_item_that_holds_it() {
        let work_item_ids: Vec<i64> = floor_of_two_alike()
            .feature_memberships
            .iter()
            .map(|feature_membership: &FeatureMembershipOfWorkItem| feature_membership.work_item_id)
            .collect();
        assert_eq!(work_item_ids, BOTH_WORK_ITEM_IDS);
    }

    #[test]
    fn a_feature_no_work_item_belongs_to_is_on_the_floor_too() {
        assert_eq!(
            synced_floor(vec![], vec![feature("41")]).features,
            [feature("41")]
        );
    }
}
