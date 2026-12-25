use std::future::Future;

use chrono::{DateTime, Utc};
use factory_domain::feature::FeatureAtSource;
use factory_domain::sync_run::{SyncCounts, SyncRun};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_store::sync_run::SyncRunStart;
use factory_store::{PgPool, StoreError, feature, sync_run, synced_work_item};

/// Where a sync writes to.
pub trait SyncStore: Sync {
    /// Records a run as running, unless one already is.
    fn start(&self) -> impl Future<Output = Result<SyncRunStart, StoreError>> + Send;
    fn last_succeeded_started_at(
        &self,
    ) -> impl Future<Output = Result<Option<DateTime<Utc>>, StoreError>> + Send;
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

    async fn last_succeeded_started_at(&self) -> Result<Option<DateTime<Utc>>, StoreError> {
        sync_run::last_succeeded_started_at(self).await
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
