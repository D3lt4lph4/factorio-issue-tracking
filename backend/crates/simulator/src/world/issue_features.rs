use chrono::{DateTime, Utc};
use factory_domain::feature_source::FeatureSource;

use crate::world::simulated_feature::SimulatedFeature;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::{FIRST_FEATURE_ID, World};

const FEATURE_TITLES: [&str; 10] = [
    "Invoice export",
    "Single sign-on",
    "Mobile navigation",
    "Audit trail",
    "Bulk import",
    "Dashboard widgets",
    "Notification centre",
    "Offline mode",
    "Search rework",
    "Role management",
];

impl World {
    /// Adds `count` features (at most as many as there are titles) and returns nothing; they are then picked from by index.
    pub fn add_features(&mut self, count: usize) {
        for title in FEATURE_TITLES.iter().take(count) {
            self.features.push(SimulatedFeature {
                id: FIRST_FEATURE_ID + self.features.len() as i64,
                title: (*title).to_string(),
            });
        }
    }

    /// A feature picked at random `percent` times in a hundred, otherwise none.
    pub fn random_feature(&mut self, percent: u32) -> Option<usize> {
        if self.features.is_empty() || !self.random.chance(percent) {
            return None;
        }
        Some(self.random.below(self.features.len()))
    }

    /// Puts the issue in a feature; with the label-prefix source this adds the feature's label.
    pub fn assign_feature(
        &mut self,
        setup: &SimulatedSetup,
        issue_id: i64,
        feature: usize,
        at: DateTime<Utc>,
    ) {
        self.issue_mut(issue_id).feature = Some(feature);
        if let FeatureSource::LabelPrefix { prefix } = &setup.factory.feature_source {
            let label = format!("{prefix}{}", self.features[feature].title);
            self.add_label(issue_id, &label, at);
        }
    }
}
