use factory_domain::computed::floor_plan::step_plan::StepPlan;

use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::random_feature_index::random_feature_index;
use crate::rules::starting_world::WorldBeingFilled;
use crate::rules::starting_world::journey::Journey;
use crate::world::days::days;

const FEATURE_CHANCE_PERCENT: usize = 70;
/// Every place of a step is filled, but for one now and then.
const UNFILLED_PLACE_CHANCE_PERCENT: usize = 40;
/// How many issues beyond its places wait before the bottleneck step.
const ISSUE_COUNT_QUEUED_BEFORE_BOTTLENECK: u32 = 3;

/// The longest an issue has been at its step, as a share of the expected days of the step (1 for exactly as long).
const LONGEST_STAY_RATIO: f64 = 1.8;
const LONGEST_STAY_RATIO_AT_BOTTLENECK: f64 = 4.0;

impl WorldBeingFilled<'_> {
    /// Puts issues on the steps of a line, about as many as each step has places, and a queue before the bottleneck step.
    pub fn add_started_issues(&mut self, line_index: usize) {
        let steps: &Vec<StepPlan> = &self.gitlab_layout.line_at(line_index).steps;
        let bottleneck_step_index: Option<usize> = bottleneck_step_index(steps);
        for (step_index, step) in steps.iter().enumerate() {
            let step_address: StepAddress = StepAddress {
                line_index,
                step_index,
            };
            if Some(step_index) == bottleneck_step_index {
                let issue_count: u32 = step.place_count + ISSUE_COUNT_QUEUED_BEFORE_BOTTLENECK;
                for _ in 0..issue_count {
                    self.add_started_issue(step_address, LONGEST_STAY_RATIO_AT_BOTTLENECK);
                }
            } else {
                for _ in 0..self.random_issue_count(step_address) {
                    self.add_started_issue(step_address, LONGEST_STAY_RATIO);
                }
            }
        }
    }

    /// The places of the step, sometimes less one. The first step and a step with a single place are always filled.
    fn random_issue_count(&mut self, step_address: StepAddress) -> u32 {
        let place_count: u32 = self.gitlab_layout.step_at(step_address).place_count;
        if step_address.step_index == 0 || place_count == 1 {
            return place_count;
        }
        let has_unfilled_place: bool = self.world.random.chance(UNFILLED_PLACE_CHANCE_PERCENT);
        if has_unfilled_place {
            place_count - 1
        } else {
            place_count
        }
    }

    fn add_started_issue(&mut self, step_address: StepAddress, longest_stay_ratio: f64) {
        let expected_days: f64 = self.gitlab_layout.step_at(step_address).expected_days;
        let days_at_step: f64 = expected_days * self.world.random.fraction() * longest_stay_ratio;
        let feature_index: Option<usize> =
            random_feature_index(&mut self.world, FEATURE_CHANCE_PERCENT);
        self.add_issue_of_journey(&Journey {
            line_index: step_address.line_index,
            last_step_index: Some(step_address.step_index),
            last_stop_entered_at: self.history_window.latest_arrival_at() - days(days_at_step),
            feature_index,
        });
    }
}

/// The step that gets a queue: the first one needing a merge request or reviewer, otherwise the second step.
fn bottleneck_step_index(steps: &[StepPlan]) -> Option<usize> {
    steps
        .iter()
        .position(|step: &StepPlan| !step.requires.is_empty())
        .or((steps.len() > 1).then_some(1))
}

#[cfg(test)]
mod tests {
    use crate::gitlab_layout::GitlabLayout;
    use crate::gitlab_layout::step_address::StepAddress;
    use crate::test_fixtures::{
        DOING_ADDRESS, RELEASE_ADDRESS, REVIEW_ADDRESS, TEST_ADDRESS, example_layout, example_world,
    };

    fn open_issue_count_at(step_address: StepAddress) -> usize {
        let gitlab_layout: GitlabLayout = example_layout();
        example_world(&gitlab_layout)
            .open_issue_ids_at_step(&gitlab_layout, step_address)
            .len()
    }

    fn place_count_at(step_address: StepAddress) -> usize {
        example_layout().step_at(step_address).place_count as usize
    }

    #[test]
    fn more_issues_are_at_the_bottleneck_step_than_it_has_places() {
        assert!(open_issue_count_at(REVIEW_ADDRESS) > place_count_at(REVIEW_ADDRESS));
    }

    #[test]
    fn the_first_step_has_at_most_one_unfilled_place() {
        assert!(open_issue_count_at(DOING_ADDRESS) >= place_count_at(DOING_ADDRESS) - 1);
    }

    #[test]
    fn the_only_place_of_a_step_is_filled() {
        assert_eq!(place_count_at(RELEASE_ADDRESS), 1);
        assert!(open_issue_count_at(RELEASE_ADDRESS) >= 1);
    }

    #[test]
    fn a_step_after_the_first_has_at_most_one_unfilled_place() {
        assert!(open_issue_count_at(TEST_ADDRESS) >= place_count_at(TEST_ADDRESS) - 1);
    }
}
