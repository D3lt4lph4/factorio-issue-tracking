use factory_domain::step::StepRequirement;

use crate::rules::open_merge_request::open_merge_request;
use crate::world::issue_position::{IssuePosition, position_of};
use crate::world::simulated_merge_request::SimulatedMergeRequest;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// Gives merge requests to the issues that are at or past a step requiring one: still open at that step (a few without a
/// reviewer), merged for the issues past it. About one issue in eight has none, to show the warning.
pub fn seed_merge_requests(world: &mut World, setup: &SimulatedSetup) {
    let mut seen_at_the_step = 0;
    for index in 0..world.issues.len() {
        let issue = &world.issues[index];
        let (id, closed) = (issue.id, issue.closed);
        let IssuePosition::Step { line, step } = position_of(setup, issue) else {
            continue;
        };
        let steps = &setup.factory.lines[line].steps;
        let Some(required) = steps
            .iter()
            .position(|step| step.requires.contains(&StepRequirement::MergeRequest))
        else {
            continue;
        };
        if step < required {
            continue;
        }
        let at_the_step = step == required && !closed;
        if at_the_step {
            seen_at_the_step += 1;
        }
        // Every fourth item at the step has no merge request, every third no reviewer; elsewhere about one in eight has none.
        let none_at_all = if at_the_step {
            seen_at_the_step % 4 == 2
        } else {
            world.random.chance(12)
        };
        if none_at_all {
            continue;
        }
        let opened_at = world.label_added_at(id, &steps[required.min(step)].label);
        let reviewer_expected = steps[required]
            .requires
            .contains(&StepRequirement::Reviewer);
        let with_reviewer = !at_the_step || !reviewer_expected || seen_at_the_step % 3 != 1;
        let count = if world.random.chance(25) { 2 } else { 1 };
        for _ in 0..count {
            open_merge_request(world, setup, id, with_reviewer, opened_at);
        }
        if !at_the_step {
            let merged_at = world.label_added_at(id, &steps[step].label);
            let issue_merge_requests = world
                .merge_requests
                .iter_mut()
                .filter(|merge_request: &&mut SimulatedMergeRequest| merge_request.issue_id == id);
            for merge_request in issue_merge_requests {
                merge_request.merged = true;
                merge_request.merged_at = Some(merged_at.max(opened_at));
                merge_request.updated_at = merged_at.max(opened_at);
            }
        }
    }
}
