use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use serde::Deserialize;

use crate::answers_json::references_json::ReferencesJson;
use crate::answers_json::user_json::{UserJson, usernames};
use crate::error::GitlabError;
use crate::requests::encoded_path::encoded_path;
use crate::requests::gitlab_client::GitlabClient;

#[derive(Debug, Deserialize)]
struct MergeRequestJson {
    id: i64,
    iid: i64,
    title: String,
    state: String,
    web_url: String,
    #[serde(default)]
    reviewers: Vec<UserJson>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    merged_at: Option<DateTime<Utc>>,
    references: ReferencesJson,
}

impl GitlabClient {
    /// The merge requests related to the issue `work_item` comes from (mentioning or closing it). GitLab gives
    /// the same one for every issue it is related to.
    pub async fn related_merge_requests(
        &self,
        work_item: &WorkItem,
    ) -> Result<Vec<MergeRequest>, GitlabError> {
        let resource_read: String = format!(
            "the merge requests related to issue {}#{}",
            work_item.project_path, work_item.iid
        );
        let path: String = format!(
            "/projects/{}/issues/{}/related_merge_requests",
            encoded_path(&work_item.project_path),
            work_item.iid
        );
        let merge_requests_json: Vec<MergeRequestJson> =
            self.get_all(&path, &[], &resource_read).await?;
        Ok(merge_requests_json
            .into_iter()
            .map(|merge_request_json: MergeRequestJson| MergeRequest {
                id: merge_request_json.id,
                iid: merge_request_json.iid,
                repository: merge_request_json.references.project_path().to_string(),
                title: merge_request_json.title,
                state: merge_request_json.state,
                web_url: merge_request_json.web_url,
                reviewers: usernames(merge_request_json.reviewers),
                created_at: merge_request_json.created_at,
                updated_at: merge_request_json.updated_at,
                merged_at: merge_request_json.merged_at,
            })
            .collect())
    }
}
