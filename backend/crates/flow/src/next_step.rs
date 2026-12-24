//! The step an item goes to after a given one: the next step of its line, or the first step of the line it feeds.

use factory_domain::factory::Factory;
use factory_domain::line::LineDestination;

use crate::step_address::StepAddress;

/// `None` after the last step of a line that `ends_at`, or when the fed line has no steps.
pub fn next_step(factory: &Factory, step_address: StepAddress) -> Option<StepAddress> {
    let line = step_address.line_in(factory);
    if step_address.step_index + 1 < line.steps.len() {
        return Some(StepAddress {
            line_index: step_address.line_index,
            step_index: step_address.step_index + 1,
        });
    }
    match &line.destination {
        LineDestination::EndsAt { .. } => None,
        LineDestination::Feeds { line: line_key } => {
            let fed_line_index = factory
                .lines
                .iter()
                .position(|line| &line.key == line_key)?;
            (!factory.lines[fed_line_index].steps.is_empty()).then_some(StepAddress {
                line_index: fed_line_index,
                step_index: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{ends, factory, feeds, line, step};

    fn two_lines() -> Factory {
        factory(vec![
            line(
                "spec",
                vec![step("spec::a", 1, 1.0), step("spec::b", 1, 1.0)],
                feeds("dev"),
            ),
            line("dev", vec![step("dev::a", 1, 1.0)], ends()),
        ])
    }

    #[test]
    fn next_in_the_same_line() {
        let factory = two_lines();
        assert_eq!(
            next_step(
                &factory,
                StepAddress {
                    line_index: 0,
                    step_index: 0
                }
            ),
            Some(StepAddress {
                line_index: 0,
                step_index: 1
            })
        );
    }

    #[test]
    fn last_step_of_a_feeding_line_leads_to_the_first_step_of_the_fed_line() {
        let factory = two_lines();
        assert_eq!(
            next_step(
                &factory,
                StepAddress {
                    line_index: 0,
                    step_index: 1
                }
            ),
            Some(StepAddress {
                line_index: 1,
                step_index: 0
            })
        );
    }

    #[test]
    fn last_step_of_an_ending_line_has_no_next() {
        let factory = two_lines();
        assert_eq!(
            next_step(
                &factory,
                StepAddress {
                    line_index: 1,
                    step_index: 0
                }
            ),
            None
        );
    }

    #[test]
    fn feeding_an_empty_line_has_no_next() {
        let factory = factory(vec![
            line("spec", vec![step("spec::a", 1, 1.0)], feeds("dev")),
            line("dev", vec![], ends()),
        ]);
        assert_eq!(
            next_step(
                &factory,
                StepAddress {
                    line_index: 0,
                    step_index: 0
                }
            ),
            None
        );
    }
}
