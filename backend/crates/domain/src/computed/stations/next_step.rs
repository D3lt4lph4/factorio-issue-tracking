//! The step an item goes to after a given one: the next step of its line, or the first step of the line it feeds.

use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::floor_plan::line_destination::LineDestination;
use crate::computed::floor_plan::line_plan::Line;

use crate::computed::place_of_work_item::step_address::StepAddress;

/// `None` after the last step of a line that `ends_at`, or when the fed line has no steps.
pub fn next_step(
    floor_configuration: &FloorConfiguration,
    step_address: StepAddress,
) -> Option<StepAddress> {
    let line: &Line = step_address.line_in(floor_configuration);
    if step_address.step_index + 1 < line.steps.len() {
        return Some(StepAddress {
            line_index: step_address.line_index,
            step_index: step_address.step_index + 1,
        });
    }
    match &line.destination {
        LineDestination::EndsAt { .. } => None,
        LineDestination::Feeds { line_key } => {
            let fed_line_index: usize = floor_configuration
                .lines
                .iter()
                .position(|line: &Line| &line.key == line_key)?;
            (!floor_configuration.lines[fed_line_index].steps.is_empty()).then_some(StepAddress {
                line_index: fed_line_index,
                step_index: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// spec (steps a and b) feeds dev (step a).
    fn floor_configuration_with_a_fed_line() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step("spec::a"))
                .with_step(step("spec::b"))
                .feeding("dev"),
            line("dev").with_step(step("dev::a")),
        ])
    }

    const FIRST_STEP_OF_SPEC: StepAddress = StepAddress {
        line_index: 0,
        step_index: 0,
    };
    const LAST_STEP_OF_SPEC: StepAddress = StepAddress {
        line_index: 0,
        step_index: 1,
    };
    const ONLY_STEP_OF_DEV: StepAddress = StepAddress {
        line_index: 1,
        step_index: 0,
    };

    #[test]
    fn a_step_leads_to_the_next_of_its_line() {
        assert_eq!(
            next_step(&floor_configuration_with_a_fed_line(), FIRST_STEP_OF_SPEC),
            Some(LAST_STEP_OF_SPEC)
        );
    }

    #[test]
    fn the_last_step_of_a_feeding_line_leads_to_the_first_step_of_the_fed_line() {
        assert_eq!(
            next_step(&floor_configuration_with_a_fed_line(), LAST_STEP_OF_SPEC),
            Some(ONLY_STEP_OF_DEV)
        );
    }

    #[test]
    fn the_last_step_of_an_ending_line_leads_to_none() {
        assert_eq!(
            next_step(&floor_configuration_with_a_fed_line(), ONLY_STEP_OF_DEV),
            None
        );
    }

    #[test]
    fn the_last_step_of_a_line_feeding_one_without_steps_leads_to_none() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("spec").with_step(step("spec::a")).feeding("dev"),
            line("dev"),
        ]);
        assert_eq!(next_step(&floor_configuration, FIRST_STEP_OF_SPEC), None);
    }
}
