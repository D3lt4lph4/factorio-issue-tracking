use chrono::{DateTime, Utc};
use factory_domain::feature::FeatureAtSource;
use factory_domain::feature_source::FeatureSource;
use factory_domain::gitlab_scope::GitlabScope;
use factory_domain::label_change::LabelChange;
use factory_domain::merge_request::MergeRequest;
use factory_domain::work_item::WorkItem;
use factory_gitlab::{GitlabClient, GitlabError, Issue};

use crate::issue_source::IssueSource;

/// The real source: a GitLab client with the configured scope and feature source.
pub struct GitlabIssueSource {
    pub client: GitlabClient,
    pub scope: GitlabScope,
    pub feature_source: FeatureSource,
}

impl IssueSource for GitlabIssueSource {
    async fn changed_issues(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Issue>, GitlabError> {
        self.client
            .changed_issues(&self.scope, &self.feature_source, since)
            .await
    }

    async fn label_changes(&self, work_item: &WorkItem) -> Result<Vec<LabelChange>, GitlabError> {
        self.client
            .label_changes(work_item.id, &work_item.project_path, work_item.iid)
            .await
    }

    async fn merge_requests(&self, work_item: &WorkItem) -> Result<Vec<MergeRequest>, GitlabError> {
        self.client
            .related_merge_requests(work_item.id, &work_item.project_path, work_item.iid)
            .await
    }

    async fn open_features(&self) -> Result<Option<Vec<FeatureAtSource>>, GitlabError> {
        match self.feature_source {
            FeatureSource::Epic => Ok(Some(self.client.open_epics(&self.scope).await?)),
            _ => Ok(None),
        }
    }
}
