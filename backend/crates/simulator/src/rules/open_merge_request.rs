use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::world::World;
use crate::world::merge_request::MergeRequest;
use crate::world::random_username::random_username;

const FIRST_MERGE_REQUEST_ID: i64 = 3000;

/// A merge request about to be opened for an issue.
#[derive(Clone, Copy)]
pub struct NewMergeRequest {
    pub issue_id: i64,
    pub has_reviewer: bool,
    pub opened_at: DateTime<Utc>,
}

/// Opens a merge request related to the issue, in a repository picked at random, with one reviewer or none.
pub fn open_merge_request(
    world: &mut World,
    gitlab_layout: &GitlabLayout,
    new_merge_request: &NewMergeRequest,
) {
    let &NewMergeRequest {
        issue_id,
        has_reviewer,
        opened_at,
    }: &NewMergeRequest = new_merge_request;
    let repository_path: String = world.random.pick(&gitlab_layout.repository_paths).clone();
    let reviewers: Vec<String> = if has_reviewer {
        vec![random_username(&mut world.random)]
    } else {
        Vec::new()
    };
    let merge_request_count_in_repository: usize = world
        .merge_requests
        .iter()
        .filter(|merge_request: &&MergeRequest| merge_request.repository_path == repository_path)
        .count();
    let title: String = world.issue(issue_id).title.clone();
    world.merge_requests.push(MergeRequest {
        id: FIRST_MERGE_REQUEST_ID + world.merge_requests.len() as i64,
        iid: merge_request_count_in_repository as i64 + 1,
        repository_path,
        issue_id,
        title,
        reviewers,
        created_at: opened_at,
        updated_at: opened_at,
        merged_at: None,
    });
    world.touch_issue(issue_id, opened_at);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{empty_world, example_issue, example_layout, example_now};

    fn reviewer_count_of_new_merge_request(has_reviewer: bool) -> usize {
        let mut world: World = empty_world();
        let new_merge_request: NewMergeRequest = NewMergeRequest {
            issue_id: example_issue().add_to(&mut world),
            has_reviewer,
            opened_at: example_now(),
        };
        open_merge_request(&mut world, &example_layout(), &new_merge_request);
        world.merge_requests[0].reviewers.len()
    }

    #[test]
    fn a_merge_request_to_review_has_one_reviewer() {
        let has_reviewer: bool = true;
        assert_eq!(reviewer_count_of_new_merge_request(has_reviewer), 1);
    }

    #[test]
    fn a_merge_request_opened_without_a_reviewer_has_none() {
        let has_reviewer: bool = false;
        assert_eq!(reviewer_count_of_new_merge_request(has_reviewer), 0);
    }
}
