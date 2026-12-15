use std::future::Future;

use chrono::{DateTime, Utc};
use factory_domain::feature::FeatureAtSource;
use factory_domain::label_change::LabelChange;
use factory_domain::merge_request::MergeRequest;
use factory_domain::work_item::WorkItem;
use factory_gitlab::{GitlabError, Issue};

/// Where a sync reads from: GitLab in production, a fake in tests.
pub trait IssueSource: Sync {
    /// The issues changed at or after `since`; all of them when `None`.
    fn changed_issues(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> impl Future<Output = Result<Vec<Issue>, GitlabError>> + Send;

    fn label_changes(
        &self,
        work_item: &WorkItem,
    ) -> impl Future<Output = Result<Vec<LabelChange>, GitlabError>> + Send;

    fn merge_requests(
        &self,
        work_item: &WorkItem,
    ) -> impl Future<Output = Result<Vec<MergeRequest>, GitlabError>> + Send;

    /// The features open at the source (the open epics); `None` when the source tells no state, as labels do.
    fn open_features(
        &self,
    ) -> impl Future<Output = Result<Option<Vec<FeatureAtSource>>, GitlabError>> + Send {
        async { Ok(None) }
    }
}
