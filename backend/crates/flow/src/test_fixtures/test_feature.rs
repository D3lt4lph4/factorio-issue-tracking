use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;

use crate::test_fixtures::{december, made_up_id};

/// A feature whose source tells no state.
pub fn feature(id: i64) -> Feature {
    Feature {
        id,
        source_ref: id.to_string(),
        title: format!("Feature {id}"),
        web_url: None,
        state: None,
        synced_at: december(7),
    }
}

/// `feature`, for a test that does not read its id.
pub fn any_feature() -> Feature {
    feature(made_up_id())
}

pub trait FeatureBuilder {
    fn in_state(self, feature_state: FeatureState) -> Self;
    /// What makes these work items members of the feature.
    fn memberships_of(&self, work_item_ids: &[i64]) -> Vec<FeatureMembership>;
}

impl FeatureBuilder for Feature {
    fn in_state(mut self, feature_state: FeatureState) -> Self {
        self.state = Some(feature_state);
        self
    }

    fn memberships_of(&self, work_item_ids: &[i64]) -> Vec<FeatureMembership> {
        work_item_ids
            .iter()
            .map(|&work_item_id: &i64| FeatureMembership {
                work_item_id,
                feature_id: self.id,
            })
            .collect()
    }
}
