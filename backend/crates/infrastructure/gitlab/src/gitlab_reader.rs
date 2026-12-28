use factory_application::ports::gitlab::gitlab_read_error::GitlabReadError;
use factory_application::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use futures::future::{BoxFuture, FutureExt, TryFutureExt};

use crate::gitlab_client::GitlabClient;

impl GitlabReader for GitlabClient {
    fn changed_issues<'a>(
        &'a self,
        issues_to_read: &'a [IssuesToRead],
        feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Vec<Issue>, GitlabReadError>> {
        self.changed_issues(issues_to_read, feature_source)
            .map_err(GitlabReadError::from)
            .boxed()
    }

    fn label_changes<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<LabelChange>, GitlabReadError>> {
        self.label_changes(work_item)
            .map_err(GitlabReadError::from)
            .boxed()
    }

    fn merge_requests<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<MergeRequest>, GitlabReadError>> {
        self.related_merge_requests(work_item)
            .map_err(GitlabReadError::from)
            .boxed()
    }

    fn open_features<'a>(
        &'a self,
        gitlab_scope: &'a GitlabScope,
        feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Option<Vec<FeatureAtSource>>, GitlabReadError>> {
        async move {
            match feature_source {
                FeatureSourcePlan::Epic => Ok(Some(self.open_epics(gitlab_scope).await?)),
                FeatureSourcePlan::LabelPrefix { .. } | FeatureSourcePlan::Parent => Ok(None),
            }
        }
        .boxed()
    }
}
