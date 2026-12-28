use crate::rules::random_feature_index::random_feature_index;
use crate::rules::starting_world::WorldBeingFilled;
use crate::rules::starting_world::journey::Journey;
use crate::world::days::days;
use factory_domain::computed::floor_plan::step_plan::StepPlan;

const FEATURE_CHANCE_PERCENT: usize = 80;
/// The longest an issue has been at its step, as a share of the expected days of the step (1 for exactly as long): some are late.
const LONGEST_STAY_RATIO: f64 = 2.6;

impl WorldBeingFilled<'_> {
    /// Spreads open issues over the steps of a line, whatever their places.
    pub fn add_issues_spread_over_steps(&mut self, line_index: usize, issue_count: u32) {
        let steps: &Vec<StepPlan> = &self.gitlab_layout.line_at(line_index).steps;
        for _ in 0..issue_count {
            let step_index: usize = self.world.random.below(steps.len());
            let days_at_step: f64 =
                steps[step_index].expected_days * self.world.random.fraction() * LONGEST_STAY_RATIO;
            let feature_index: Option<usize> =
                random_feature_index(&mut self.world, FEATURE_CHANCE_PERCENT);
            self.add_issue_of_journey(&Journey {
                line_index,
                last_step_index: Some(step_index),
                last_stop_entered_at: self.history_window.latest_arrival_at() - days(days_at_step),
                feature_index,
            });
        }
    }
}
