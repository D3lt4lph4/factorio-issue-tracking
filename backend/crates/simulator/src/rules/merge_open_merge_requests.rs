use chrono::{DateTime, Utc};

use crate::world::world_state::World;

/// Merges every open merge request related to the issue.
pub fn merge_open_merge_requests(world: &mut World, issue_id: i64, at: DateTime<Utc>) {
    let mut merged_any = false;
    for merge_request in world
        .merge_requests
        .iter_mut()
        .filter(|merge_request| merge_request.issue_id == issue_id && !merge_request.merged)
    {
        merge_request.merged = true;
        merge_request.merged_at = Some(at);
        merge_request.updated_at = at;
        merged_any = true;
    }
    if merged_any {
        world.touch_issue(issue_id, at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::open_merge_request::open_merge_request;
    use crate::test_fixtures::{example_now, example_setup};

    #[test]
    fn open_merge_requests_become_merged_and_stamp_the_issue() {
        let setup = example_setup();
        let mut world = World::new(2);
        let now = example_now();
        let id = world.create_issue("g/p", "t".into(), vec![], now);
        open_merge_request(&mut world, &setup, id, true, now);
        open_merge_request(&mut world, &setup, id, false, now);
        assert_eq!(world.merge_requests[0].reviewers.len(), 1);
        assert!(world.merge_requests[1].reviewers.is_empty());
        let later = now + chrono::Duration::hours(2);
        merge_open_merge_requests(&mut world, id, later);
        assert!(
            world
                .merge_requests
                .iter()
                .all(|mr| mr.merged && mr.merged_at == Some(later))
        );
        assert_eq!(world.issue(id).updated_at, later);
    }
}
