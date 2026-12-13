//! The step an item goes to after a given one: the next step of its line, or the first step of the line it feeds.

use factory_domain::factory::Factory;
use factory_domain::line::LineDestination;

use crate::step_at::StepAt;

/// `None` after the last step of a line that `ends_at`, or when the fed line has no steps.
pub fn next_step(factory: &Factory, at: StepAt) -> Option<StepAt> {
    let line = at.line_in(factory);
    if at.step + 1 < line.steps.len() {
        return Some(StepAt {
            line: at.line,
            step: at.step + 1,
        });
    }
    match &line.destination {
        LineDestination::EndsAt { .. } => None,
        LineDestination::Feeds { line: key } => {
            let fed = factory.lines.iter().position(|other| &other.key == key)?;
            (!factory.lines[fed].steps.is_empty()).then_some(StepAt { line: fed, step: 0 })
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
        let f = two_lines();
        assert_eq!(
            next_step(&f, StepAt { line: 0, step: 0 }),
            Some(StepAt { line: 0, step: 1 })
        );
    }

    #[test]
    fn last_step_of_a_feeding_line_leads_to_the_first_step_of_the_fed_line() {
        let f = two_lines();
        assert_eq!(
            next_step(&f, StepAt { line: 0, step: 1 }),
            Some(StepAt { line: 1, step: 0 })
        );
    }

    #[test]
    fn last_step_of_an_ending_line_has_no_next() {
        let f = two_lines();
        assert_eq!(next_step(&f, StepAt { line: 1, step: 0 }), None);
    }

    #[test]
    fn feeding_an_empty_line_has_no_next() {
        let f = factory(vec![
            line("spec", vec![step("spec::a", 1, 1.0)], feeds("dev")),
            line("dev", vec![], ends()),
        ]);
        assert_eq!(next_step(&f, StepAt { line: 0, step: 0 }), None);
    }
}
