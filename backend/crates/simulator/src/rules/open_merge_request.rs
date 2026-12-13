use chrono::{DateTime, Utc};

use crate::world::simulated_merge_request::SimulatedMergeRequest;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::simulated_users::SIMULATED_USERS;
use crate::world::world_state::{FIRST_MERGE_REQUEST_ID, World};

/// Opens a merge request related to the issue, in a repository picked at random, with one reviewer or none.
pub fn open_merge_request(
    world: &mut World,
    setup: &SimulatedSetup,
    issue_id: i64,
    with_reviewer: bool,
    at: DateTime<Utc>,
) {
    let repository = world.random.pick(&setup.repositories).clone();
    let reviewers = if with_reviewer {
        vec![world.random.pick(&SIMULATED_USERS).to_string()]
    } else {
        Vec::new()
    };
    let iid = world
        .merge_requests
        .iter()
        .filter(|merge_request| merge_request.repository == repository)
        .count() as i64
        + 1;
    let title = world.issue(issue_id).title.clone();
    world.merge_requests.push(SimulatedMergeRequest {
        id: FIRST_MERGE_REQUEST_ID + world.merge_requests.len() as i64,
        iid,
        repository,
        issue_id,
        title,
        merged: false,
        reviewers,
        created_at: at,
        updated_at: at,
        merged_at: None,
    });
    world.touch_issue(issue_id, at);
}
