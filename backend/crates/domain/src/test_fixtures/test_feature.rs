use crate::aggregates::feature::Feature;
use crate::aggregates::feature::feature_state::FeatureState;
use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;
use crate::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;

use crate::test_fixtures::made_up_id;

/// A feature whose source tells no state.
pub fn feature(id: &str) -> Feature {
    Feature {
        id: id.to_string(),
        title: format!("Feature {id}"),
        web_url: None,
        state: None,
    }
}

/// `feature`, for a test that does not read its id.
pub fn any_feature() -> Feature {
    feature(&made_up_id().to_string())
}

pub trait FeatureBuilder {
    fn in_state(self, feature_state: FeatureState) -> Self;
    /// What makes these work items members of the feature.
    fn memberships_of(&self, work_item_ids: &[i64]) -> Vec<FeatureMembershipOfWorkItem>;
}

impl FeatureBuilder for Feature {
    fn in_state(mut self, feature_state: FeatureState) -> Self {
        self.state = Some(feature_state);
        self
    }

    fn memberships_of(&self, work_item_ids: &[i64]) -> Vec<FeatureMembershipOfWorkItem> {
        work_item_ids
            .iter()
            .map(|&work_item_id: &i64| FeatureMembershipOfWorkItem {
                work_item_id,
                feature_membership: FeatureMembership {
                    feature_id: self.id.clone(),
                },
            })
            .collect()
    }
}
