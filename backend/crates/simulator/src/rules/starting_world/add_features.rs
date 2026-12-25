use crate::rules::starting_world::WorldBeingFilled;
use crate::world::feature::Feature;

const FIRST_FEATURE_ID: i64 = 5000;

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

impl WorldBeingFilled<'_> {
    /// Adds the features, at most as many as there are titles.
    pub fn add_features(&mut self, feature_count: u32) {
        for title in FEATURE_TITLES.iter().take(feature_count as usize) {
            self.world.features.push(Feature {
                id: FIRST_FEATURE_ID + self.world.features.len() as i64,
                title: (*title).to_string(),
            });
        }
    }
}
