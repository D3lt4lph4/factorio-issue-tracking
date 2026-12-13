use chrono::{DateTime, Utc};
use factory_domain::step::StepRequirement;

use crate::rules::merge_open_merge_requests::merge_open_merge_requests;
use crate::rules::open_merge_request::open_merge_request;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::simulated_users::SIMULATED_USERS;
use crate::world::world_state::World;

/// Moves an issue from one step of a line to another: swaps the step labels and keeps the merge requests in step with it
/// (a merge request is opened on entering a step that requires one, usually with a reviewer; merged on leaving it).
pub fn move_to_step(
    world: &mut World,
    setup: &SimulatedSetup,
    issue_id: i64,
    line: usize,
    from_step: usize,
    to_step: usize,
    now: DateTime<Utc>,
) {
    let steps = &setup.factory.lines[line].steps;
    let from = &steps[from_step];
    let to = &steps[to_step];
    world.remove_label(issue_id, &from.label, now);
    world.add_label(issue_id, &to.label, now);
    if world.issue(issue_id).assignees.is_empty() {
        let user = world.random.pick(&SIMULATED_USERS).to_string();
        world.issue_mut(issue_id).assignees.push(user);
    }
    if from.requires.contains(&StepRequirement::MergeRequest) {
        merge_open_merge_requests(world, issue_id, now);
    }
    if to.requires.contains(&StepRequirement::MergeRequest) && world.random.chance(88) {
        let with_reviewer = world.random.chance(75);
        open_merge_request(world, setup, issue_id, with_reviewer, now);
    }
}
