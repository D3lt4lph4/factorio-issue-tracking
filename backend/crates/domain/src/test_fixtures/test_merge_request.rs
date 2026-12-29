use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::computed::synced_floor::merge_request_of_work_item::MergeRequestOfWorkItem;

use crate::test_fixtures::{december, made_up_id};

/// An open merge request without reviewer.
pub fn merge_request_in(repository: &str) -> MergeRequest {
    let id: i64 = made_up_id();
    MergeRequest {
        id,
        iid: id,
        repository: repository.to_string(),
        title: format!("Merge request {id}"),
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/-/merge_requests/{id}"),
        reviewers: vec![],
        created_at: december(7),
        updated_at: december(7),
        merged_at: None,
    }
}

pub trait MergeRequestBuilder {
    fn reviewed_by(self, reviewer: &str) -> Self;
    /// Closed without being merged.
    fn abandoned(self) -> Self;
    /// As the floor lists it, with the id of the work item that holds it.
    fn of_work_item(self, work_item_id: i64) -> MergeRequestOfWorkItem;
}

impl MergeRequestBuilder for MergeRequest {
    fn reviewed_by(mut self, reviewer: &str) -> Self {
        self.reviewers.push(reviewer.to_string());
        self
    }

    fn abandoned(mut self) -> Self {
        self.state = "closed".to_string();
        self
    }

    fn of_work_item(self, work_item_id: i64) -> MergeRequestOfWorkItem {
        MergeRequestOfWorkItem {
            work_item_id,
            merge_request: self,
        }
    }
}
