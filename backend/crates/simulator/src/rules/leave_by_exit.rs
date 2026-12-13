use chrono::{DateTime, Utc};

use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Now and then an item of a line that has exits leaves by one of them: it loses its step label, gets the exit label and closes.
pub fn leave_by_exit(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    for line in 0..setup.factory.lines.len() {
        let line_config = &setup.factory.lines[line];
        if line_config.exits.is_empty() || !world.random.chance(20) {
            continue;
        }
        let step = world
            .random
            .below(line_config.steps.len().saturating_sub(1).max(1));
        let Some(&id) = world.open_issue_ids_at_step(setup, line, step).last() else {
            continue;
        };
        let exit = world.random.below(line_config.exits.len());
        world.remove_label(id, &line_config.steps[step].label, now);
        world.add_label(id, &line_config.exits[exit].label, now);
        world.close_issue(id, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{example_now, example_setup, example_world};
    use crate::world::issue_position::{IssuePosition, position_of};

    #[test]
    fn leaving_items_carry_the_exit_label_and_are_closed() {
        let setup = example_setup();
        let mut world = example_world(&setup);
        let now = example_now() + chrono::Duration::hours(1);
        let exits_before = world
            .issues
            .iter()
            .filter(|issue| matches!(position_of(&setup, issue), IssuePosition::Exit { .. }))
            .count();
        for _ in 0..40 {
            leave_by_exit(&mut world, &setup, now);
        }
        let left: Vec<_> = world
            .issues
            .iter()
            .filter(|issue| issue.closed_at == Some(now))
            .collect();
        assert!(!left.is_empty());
        assert!(
            left.iter()
                .all(|issue| issue.labels.contains(&"functional::no-dev".to_string()))
        );
        let exits_after = world
            .issues
            .iter()
            .filter(|issue| matches!(position_of(&setup, issue), IssuePosition::Exit { .. }))
            .count();
        assert_eq!(exits_after - exits_before, left.len());
    }
}
