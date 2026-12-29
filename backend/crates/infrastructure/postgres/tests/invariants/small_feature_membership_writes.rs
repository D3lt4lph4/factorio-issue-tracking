//! Every way a sync puts a work item in a few features, and every membership alone, of a work item and a feature that may
//! be kept or never are.

use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;

use crate::every_sequence::every_subset;
use crate::floor_write::FloorWrite;
use crate::small_synced_work_items::{WORK_ITEM_ID_NEVER_KEPT, WORK_ITEM_IDS, reading_in_features};

/// The features a work item may belong to.
const FEATURE_IDS: [&str; 2] = ["41", "52"];
/// Of no feature.
const FEATURE_ID_NEVER_KEPT: &str = "99";

pub fn every_write_of_a_feature_membership() -> Vec<FloorWrite> {
    let mut floor_writes: Vec<FloorWrite> = vec![];
    for work_item_id in WORK_ITEM_IDS {
        for feature_ids in every_subset(&FEATURE_IDS) {
            floor_writes.push(FloorWrite::ReadingOfWorkItem(Box::new(
                reading_in_features(work_item_id, &feature_ids),
            )));
        }
    }
    for work_item_id in [WORK_ITEM_IDS[0], WORK_ITEM_IDS[1], WORK_ITEM_ID_NEVER_KEPT] {
        for feature_id in [FEATURE_IDS[0], FEATURE_ID_NEVER_KEPT] {
            floor_writes.push(FloorWrite::FeatureMembership(FeatureMembershipOfWorkItem {
                work_item_id,
                feature_membership: FeatureMembership {
                    feature_id: feature_id.to_string(),
                },
            }));
        }
    }
    floor_writes
}
