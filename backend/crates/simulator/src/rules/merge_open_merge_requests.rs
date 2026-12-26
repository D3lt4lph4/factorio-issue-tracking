use chrono::{DateTime, Utc};

use crate::world::World;

/// Merges every open merge request related to the issue.
pub fn merge_open_merge_requests(world: &mut World, issue_id: i64, merged_at: DateTime<Utc>) {
    let mut has_merged: bool = false;
    for merge_request in &mut world.merge_requests {
        if merge_request.issue_id == issue_id && !merge_request.is_merged() {
            merge_request.merged_at = Some(merged_at);
            merge_request.updated_at = merged_at;
            has_merged = true;
        }
    }
    if has_merged {
        world.touch_issue(issue_id, merged_at);
    }
}

#[cfg(test)]
mod tests {
    use crate::world::merge_request::MergeRequest;
    use chrono::Duration;

    use super::*;
    use crate::rules::open_merge_request::{NewMergeRequest, open_merge_request};
    use crate::test_fixtures::{empty_world, example_issue, example_layout, example_now};

    fn open_merge_request_now(world: &mut World, issue_id: i64) {
        let new_merge_request: NewMergeRequest = NewMergeRequest {
            issue_id,
            has_reviewer: true,
            opened_at: example_now(),
        };
        open_merge_request(world, &example_layout(), &new_merge_request);
    }

    #[test]
    fn every_open_merge_request_of_the_issue_is_merged() {
        let mut world: World = empty_world();
        let issue_id: i64 = example_issue().add_to(&mut world);
        open_merge_request_now(&mut world, issue_id);
        open_merge_request_now(&mut world, issue_id);
        let merged_at: DateTime<Utc> = example_now() + Duration::hours(2);
        merge_open_merge_requests(&mut world, issue_id, merged_at);
        assert!(
            world
                .merge_requests
                .iter()
                .all(|merge_request: &MergeRequest| merge_request.merged_at == Some(merged_at))
        );
    }

    #[test]
    fn merging_updates_the_issue() {
        let mut world: World = empty_world();
        let issue_id: i64 = example_issue().add_to(&mut world);
        open_merge_request_now(&mut world, issue_id);
        let merged_at: DateTime<Utc> = example_now() + Duration::hours(2);
        merge_open_merge_requests(&mut world, issue_id, merged_at);
        assert_eq!(world.issue(issue_id).updated_at, merged_at);
    }

    #[test]
    fn the_merge_requests_of_other_issues_stay_open() {
        let mut world: World = empty_world();
        let merged_issue_id: i64 = example_issue().add_to(&mut world);
        let other_issue_id: i64 = example_issue().add_to(&mut world);
        open_merge_request_now(&mut world, other_issue_id);
        merge_open_merge_requests(&mut world, merged_issue_id, example_now());
        assert!(!world.merge_requests[0].is_merged());
    }
}
