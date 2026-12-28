use factory_domain::computed::floor_plan::step_plan::StepPlan;

/// The chance of a step expected to take one day; a step of two days has half of it, and so on.
const CHANCE_PERCENT_OF_ONE_DAY_STEP: f64 = 160.0;
const LOWEST_CHANCE_PERCENT: f64 = 25.0;
const HIGHEST_CHANCE_PERCENT: f64 = 80.0;
/// Steps that need a merge request or a reviewer are this many times slower, so that queues form before them.
const SLOWDOWN_RATIO_OF_REQUIREMENTS: usize = 2;

/// How likely an issue worked on at a step moves on in one advance: the shorter the expected stay, the likelier.
pub fn move_chance_percent(step: &StepPlan) -> usize {
    let chance_percent: usize = (CHANCE_PERCENT_OF_ONE_DAY_STEP / step.expected_days)
        .clamp(LOWEST_CHANCE_PERCENT, HIGHEST_CHANCE_PERCENT)
        as usize;
    if step.requires.is_empty() {
        chance_percent
    } else {
        chance_percent / SLOWDOWN_RATIO_OF_REQUIREMENTS
    }
}

#[cfg(test)]
mod tests {
    use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;

    use super::*;
    use crate::test_fixtures::{TEST_ADDRESS, example_layout};

    const CHANCE_PERCENT_OF_TWO_DAY_STEP: usize = 80;

    /// A step that requires nothing.
    fn step_of_expected_days(expected_days: f64) -> StepPlan {
        let mut step: StepPlan = example_layout().step_at(TEST_ADDRESS).clone();
        step.expected_days = expected_days;
        step
    }

    #[test]
    fn a_stay_expected_to_be_twice_as_long_halves_the_chance() {
        assert_eq!(
            move_chance_percent(&step_of_expected_days(2.0)),
            CHANCE_PERCENT_OF_TWO_DAY_STEP
        );
        assert_eq!(
            move_chance_percent(&step_of_expected_days(4.0)),
            CHANCE_PERCENT_OF_TWO_DAY_STEP / 2
        );
    }

    #[test]
    fn a_requirement_halves_the_chance() {
        let mut step: StepPlan = step_of_expected_days(2.0);
        step.requires = vec![StepRequirement::Reviewer];
        assert_eq!(
            move_chance_percent(&step),
            CHANCE_PERCENT_OF_TWO_DAY_STEP / 2
        );
    }
}
