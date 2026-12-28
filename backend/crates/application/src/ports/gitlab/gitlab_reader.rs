use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use futures::future::{BoxFuture, FutureExt};

use crate::ports::gitlab::gitlab_read_error::GitlabReadError;

/// What a sync run reads from GitLab.
pub trait GitlabReader: Send + Sync {
    /// Each issue once, even when it is found through several groups or projects.
    fn changed_issues<'a>(
        &'a self,
        issues_to_read: &'a [IssuesToRead],
        feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Vec<Issue>, GitlabReadError>>;

    fn label_changes<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<LabelChange>, GitlabReadError>>;

    fn merge_requests<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<MergeRequest>, GitlabReadError>>;

    /// The features open at the source (the open epics); `None` when the source tells no state, as labels do.
    fn open_features<'a>(
        &'a self,
        _gitlab_scope: &'a GitlabScope,
        _feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Option<Vec<FeatureAtSource>>, GitlabReadError>> {
        async { Ok(None) }.boxed()
    }
}

/// An issue read from GitLab, with the features it belongs to under the configured feature source.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub work_item: WorkItem,
    pub features: Vec<FeatureAtSource>,
}
