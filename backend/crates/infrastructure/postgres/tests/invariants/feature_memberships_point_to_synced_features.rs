use crate::checked_after_every_write::check_after_every_write;
use crate::small_feature_membership_writes::every_write_of_a_feature_membership;
use crate::stored_rows::StoredRows;

#[tokio::test]
async fn every_feature_membership_kept_is_in_a_feature_that_is_kept() {
    check_after_every_write(
        "feature memberships point to synced features",
        &every_write_of_a_feature_membership(),
        |stored_rows: &StoredRows| {
            for feature_membership_of_work_item in &stored_rows.feature_memberships {
                assert!(
                    stored_rows.feature_ids.contains(
                        &feature_membership_of_work_item
                            .feature_membership
                            .feature_id
                    ),
                    "a feature membership is in a feature that is not kept\n{stored_rows:#?}"
                );
            }
            stored_rows.feature_memberships.len()
        },
    )
    .await;
}
