use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::computed::synced_floor::SyncedFloor;

use crate::checked_after_every_write::check_after_every_write;
use crate::small_feature_membership_writes::every_write_of_a_feature_membership;

#[tokio::test]
async fn every_feature_membership_kept_is_in_a_feature_that_is_kept() {
    check_after_every_write(
        "feature memberships point to synced features",
        &every_write_of_a_feature_membership(),
        |synced_floor: &SyncedFloor| {
            for feature_membership in &synced_floor.feature_memberships {
                assert_is_in_a_kept_feature(synced_floor, feature_membership);
            }
            synced_floor.feature_memberships.len()
        },
    )
    .await;
}

fn assert_is_in_a_kept_feature(synced_floor: &SyncedFloor, feature_membership: &FeatureMembership) {
    assert!(
        synced_floor
            .features
            .iter()
            .any(|feature: &Feature| feature.id == feature_membership.feature_id),
        "a feature membership is in a feature that is not kept\n{synced_floor:#?}"
    );
}
