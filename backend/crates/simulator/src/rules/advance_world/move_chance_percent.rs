use factory_domain::step::Step;

/// The chance of a step expected to take one day; a step of two days has half of it, and so on.
const CHANCE_PERCENT_OF_ONE_DAY_STEP: f64 = 160.0;
const LOWEST_CHANCE_PERCENT: f64 = 25.0;
const HIGHEST_CHANCE_PERCENT: f64 = 80.0;
/// Steps that need a merge request or a reviewer are this many times slower, so that queues form before them.
const SLOWDOWN_RATIO_OF_REQUIREMENTS: usize = 2;

/// How likely an issue worked on at a step moves on in one advance: the shorter the expected stay, the likelier.
pub fn move_chance_percent(step: &Step) -> usize {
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
    use crate::gitlab_layout::GitlabLayout;
    use factory_domain::step::StepRequirement;

    use super::*;
    use crate::test_fixtures::{DOING_ADDRESS, TEST_ADDRESS, example_layout};

    #[test]
    fn a_longer_expected_stay_lowers_the_chance() {
        let gitlab_layout: GitlabLayout = example_layout();
        // Four days expected at Doing, two at Test.
        assert_eq!(
            move_chance_percent(gitlab_layout.step_at(DOING_ADDRESS)),
            40
        );
        assert_eq!(move_chance_percent(gitlab_layout.step_at(TEST_ADDRESS)), 80);
    }

    #[test]
    fn a_requirement_halves_the_chance() {
        let mut step: Step = example_layout().step_at(TEST_ADDRESS).clone();
        step.requires = vec![StepRequirement::Reviewer];
        assert_eq!(move_chance_percent(&step), 40);
    }
}
