use std::future::Future;

use chrono::{DateTime, Utc};
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_postgres::sync_run::SyncRunStart;
use factory_postgres::{
    PgPool, StoreError, feature, gitlab_scope_part, sync_run, synced_work_item,
};

/// Where a sync writes to.
pub trait SyncStore: Sync {
    /// Records a run as running, unless one already is.
    fn start(&self) -> impl Future<Output = Result<SyncRunStart, StoreError>> + Send;
    /// When the last run that read this group or project to its end started; `None` when none ever did.
    fn last_read_at(
        &self,
        gitlab_scope_part: &GitlabScopePart,
    ) -> impl Future<Output = Result<Option<DateTime<Utc>>, StoreError>> + Send;
    /// Records that a run started at `last_read_at` read this group or project to its end.
    fn save_last_read_at(
        &self,
        gitlab_scope_part: &GitlabScopePart,
        last_read_at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn save(
        &self,
        synced_work_item: &SyncedWorkItem,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    /// Records the features open at the source; every other stored feature becomes closed.
    fn save_open_features(
        &self,
        open_features_at_source: &[FeatureAtSource],
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn finish_succeeded(
        &self,
        sync_run_id: i64,
        sync_counts: SyncCounts,
    ) -> impl Future<Output = Result<SyncRun, StoreError>> + Send;
    fn finish_failed(
        &self,
        sync_run_id: i64,
        error_message: &str,
    ) -> impl Future<Output = Result<SyncRun, StoreError>> + Send;
}

impl SyncStore for PgPool {
    async fn start(&self) -> Result<SyncRunStart, StoreError> {
        sync_run::start(self).await
    }

    async fn last_read_at(
        &self,
        gitlab_scope_part: &GitlabScopePart,
    ) -> Result<Option<DateTime<Utc>>, StoreError> {
        gitlab_scope_part::last_read_at(self, gitlab_scope_part).await
    }

    async fn save_last_read_at(
        &self,
        gitlab_scope_part: &GitlabScopePart,
        last_read_at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        gitlab_scope_part::save_last_read_at(self, gitlab_scope_part, last_read_at).await
    }

    async fn save(&self, synced_work_item: &SyncedWorkItem) -> Result<(), StoreError> {
        synced_work_item::save(self, synced_work_item).await
    }

    async fn save_open_features(
        &self,
        open_features_at_source: &[FeatureAtSource],
    ) -> Result<(), StoreError> {
        feature::save_open(self, open_features_at_source).await
    }

    async fn finish_succeeded(
        &self,
        sync_run_id: i64,
        sync_counts: SyncCounts,
    ) -> Result<SyncRun, StoreError> {
        sync_run::finish_succeeded(self, sync_run_id, sync_counts).await
    }

    async fn finish_failed(
        &self,
        sync_run_id: i64,
        error_message: &str,
    ) -> Result<SyncRun, StoreError> {
        sync_run::finish_failed(self, sync_run_id, error_message).await
    }
}
