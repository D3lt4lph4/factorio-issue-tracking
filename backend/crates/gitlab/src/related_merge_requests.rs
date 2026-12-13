use chrono::{DateTime, Utc};
use factory_domain::merge_request::MergeRequest;
use serde::Deserialize;

use crate::error::GitlabError;
use crate::fetch_pages::encode_path;
use crate::gitlab_client::GitlabClient;

#[derive(Debug, Deserialize)]
struct MergeRequestJson {
    id: i64,
    iid: i64,
    title: String,
    state: String,
    web_url: String,
    #[serde(default)]
    reviewers: Vec<ReviewerJson>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    merged_at: Option<DateTime<Utc>>,
    references: ReferencesJson,
}

#[derive(Debug, Deserialize)]
struct ReviewerJson {
    username: String,
}

#[derive(Debug, Deserialize)]
struct ReferencesJson {
    /// `group/project!12`
    full: String,
}

impl GitlabClient {
    /// The merge requests related to one issue (mentioning or closing it), linked to work item `work_item_id`.
    pub async fn related_merge_requests(
        &self,
        work_item_id: i64,
        project_path: &str,
        iid: i64,
    ) -> Result<Vec<MergeRequest>, GitlabError> {
        let what = format!("the merge requests related to issue {project_path}#{iid}");
        let path = format!(
            "/projects/{}/issues/{iid}/related_merge_requests",
            encode_path(project_path)
        );
        let merge_requests: Vec<MergeRequestJson> = self.get_all(&path, &[], &what).await?;
        Ok(merge_requests
            .into_iter()
            .map(|json| MergeRequest {
                id: json.id,
                iid: json.iid,
                repository: json
                    .references
                    .full
                    .rsplit_once('!')
                    .map_or(json.references.full.as_str(), |(path, _)| path)
                    .to_string(),
                work_item_id: Some(work_item_id),
                title: json.title,
                state: json.state,
                web_url: json.web_url,
                reviewers: json
                    .reviewers
                    .into_iter()
                    .map(|user| user.username)
                    .collect(),
                created_at: json.created_at,
                updated_at: json.updated_at,
                merged_at: json.merged_at,
            })
            .collect())
    }
}
