use factory_domain::merge_request::MergeRequest;

use crate::test_fixtures::december;

/// An open merge request without reviewer, linked to no work item yet.
pub fn merge_request(id: i64) -> MergeRequest {
    MergeRequest {
        id,
        iid: id,
        repository: "api".to_string(),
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
    fn in_repository(self, repository: &str) -> Self;
    fn reviewed_by(self, reviewer: &str) -> Self;
    /// Closed without being merged.
    fn abandoned(self) -> Self;
}

impl MergeRequestBuilder for MergeRequest {
    fn of_work_item(mut self, work_item_id: i64) -> Self {
        self.work_item_id = Some(work_item_id);
        self
    }

    fn in_repository(mut self, repository: &str) -> Self {
        self.repository = repository.to_string();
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
