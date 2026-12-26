use crate::rules::random_feature_index::random_feature_index;
use crate::rules::starting_world::WorldBeingFilled;
use crate::rules::starting_world::journey::Journey;
use crate::world::days::days;

const FEATURE_CHANCE_PERCENT: usize = 70;
const LONGEST_DAYS_STORED: f64 = 57.0;

impl WorldBeingFilled<'_> {
    /// Fills the storage of a line with issues stored for anything up to about two months.
    pub fn add_stored_issues(&mut self, line_index: usize, issue_count: u32) {
        for _ in 0..issue_count {
            let days_stored: f64 = self.world.random.fraction() * LONGEST_DAYS_STORED;
            let feature_index: Option<usize> =
                random_feature_index(&mut self.world, FEATURE_CHANCE_PERCENT);
            self.add_issue_of_journey(&Journey {
                line_index,
                last_step_index: None,
                last_stop_entered_at: self.history_window.latest_arrival_at() - days(days_stored),
                feature_index,
            });
        }
    }
}
