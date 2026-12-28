use std::future::Future;

use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_gitlab::{GitlabError, Issue, IssuesToRead};

/// Where a sync reads from.
pub trait IssueSource: Sync {
    /// The groups and projects a sync reads.
    fn gitlab_scope_parts(&self) -> Vec<GitlabScopePart>;

    /// Each issue once, even when it is found through several groups or projects.
    fn changed_issues(
        &self,
        issues_to_read: &[IssuesToRead],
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
