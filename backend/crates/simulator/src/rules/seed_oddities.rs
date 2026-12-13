use chrono::{DateTime, Duration, Utc};

use crate::world::issue_position::{IssuePosition, position_of};
use crate::world::issue_title::title_without_identifier;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

const WITHOUT_IDENTIFIER: usize = 4;
const WITH_TWO_STEP_LABELS: usize = 2;

/// Plants what the floor should warn about: a few open items on steps whose title lacks the task identifier,
/// and a couple that carry the labels of two steps.
pub fn seed_oddities(world: &mut World, setup: &SimulatedSetup, now: DateTime<Utc>) {
    let on_steps: Vec<(i64, usize, usize)> = world
        .issues
        .iter()
        .filter(|issue| !issue.closed)
        .filter_map(|issue| match position_of(setup, issue) {
            IssuePosition::Step { line, step } => Some((issue.id, line, step)),
            _ => None,
        })
        .collect();
    if on_steps.is_empty() {
        return;
    }
    if setup.task_identifier.is_some() {
        for _ in 0..WITHOUT_IDENTIFIER {
            let (id, _, _) = on_steps[world.random.below(on_steps.len())];
            let title = title_without_identifier(&world.issue(id).title);
            world.issue_mut(id).title = title;
        }
    }
    let with_a_next_step: Vec<_> = on_steps
        .iter()
        .filter(|(_, line, step)| step + 1 < setup.factory.lines[*line].steps.len())
        .collect();
    if with_a_next_step.is_empty() {
        return;
    }
    for _ in 0..WITH_TWO_STEP_LABELS {
        let &&(id, line, step) = &with_a_next_step[world.random.below(with_a_next_step.len())];
        let next = &setup.factory.lines[line].steps[step + 1].label;
        world.add_label(id, next, now - Duration::minutes(30));
    }
}
