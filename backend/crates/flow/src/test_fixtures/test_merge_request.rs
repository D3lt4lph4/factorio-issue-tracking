use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;

use crate::test_fixtures::{december, made_up_id};

/// An open merge request without reviewer, linked to no work item yet.
pub fn merge_request_in(repository: &str) -> MergeRequest {
    let id: i64 = made_up_id();
    MergeRequest {
        id,
        iid: id,
        repository: repository.to_string(),
        work_item_id: None,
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
    fn of_work_item(self, work_item_id: i64) -> Self;
    fn reviewed_by(self, reviewer: &str) -> Self;
    /// Closed without being merged.
    fn abandoned(self) -> Self;
}

impl MergeRequestBuilder for MergeRequest {
    fn of_work_item(mut self, work_item_id: i64) -> Self {
        self.work_item_id = Some(work_item_id);
        self
    }

    fn reviewed_by(mut self, reviewer: &str) -> Self {
        self.reviewers.push(reviewer.to_string());
        self
    }

    fn abandoned(mut self) -> Self {
        self.state = "closed".to_string();
        self
    }
}
