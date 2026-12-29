use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;

/// A feature membership with the id of the synced work item that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureMembershipOfWorkItem {
    pub work_item_id: i64,
    pub feature_membership: FeatureMembership,
}
