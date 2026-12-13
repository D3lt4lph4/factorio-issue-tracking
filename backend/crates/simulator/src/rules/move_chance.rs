use factory_domain::step::Step;

/// How likely, in percent, an item working at a step moves on in one advance: shorter expected stays move faster,
/// and steps that need a merge request or a reviewer are twice as slow, so that queues form before them.
pub fn move_chance_percent(step: &Step) -> u32 {
    let base = (160.0 / step.expected_days.max(0.5)).clamp(25.0, 80.0) as u32;
    if step.requires.is_empty() {
        base
    } else {
        base / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT, example_setup};

    #[test]
    fn long_steps_are_slower_and_review_like_steps_slower_still() {
        let setup = example_setup();
        let steps = &setup.factory.lines[DEVELOPMENT].steps;
        let doing = move_chance_percent(&steps[0]);
        let review = move_chance_percent(&steps[1]);
        let test = move_chance_percent(&steps[2]);
        assert_eq!((doing, review, test), (40, 40, 80));
        assert!(review < test);
    }
}
