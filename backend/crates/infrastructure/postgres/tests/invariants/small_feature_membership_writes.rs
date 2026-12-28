//! Every way a sync puts a work item in a few features, and every membership alone, of a work item and a feature that may
//! be kept or never are.

use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;

use crate::every_sequence::every_subset;
use crate::floor_write::FloorWrite;
use crate::small_synced_work_items::{
    WORK_ITEM_ID_NEVER_KEPT, WORK_ITEM_IDS, synced_work_item_in_features,
};

/// What the source calls the features a work item may belong to.
const FEATURE_SOURCE_REFS: [&str; 2] = ["41", "52"];
/// The database gives the first feature it keeps the id 1.
const FIRST_FEATURE_ID: i64 = 1;
/// Far more than the features ever kept here.
const FEATURE_ID_NEVER_KEPT: i64 = 99;

pub fn every_write_of_a_feature_membership() -> Vec<FloorWrite> {
    let mut floor_writes: Vec<FloorWrite> = vec![];
    for work_item_id in WORK_ITEM_IDS {
        for feature_source_refs in every_subset(&FEATURE_SOURCE_REFS) {
            floor_writes.push(FloorWrite::SyncedWorkItem(Box::new(
                synced_work_item_in_features(work_item_id, &feature_source_refs),
            )));
        }
    }
    for work_item_id in [WORK_ITEM_IDS[0], WORK_ITEM_IDS[1], WORK_ITEM_ID_NEVER_KEPT] {
        for feature_id in [FIRST_FEATURE_ID, FEATURE_ID_NEVER_KEPT] {
            floor_writes.push(FloorWrite::FeatureMembership(FeatureMembership {
                work_item_id,
                feature_id,
            }));
        }
    }
    floor_writes
}
