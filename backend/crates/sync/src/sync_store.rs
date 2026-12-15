use std::future::Future;

use chrono::{DateTime, Utc};
use factory_domain::feature::FeatureAtSource;
use factory_domain::sync_run::{SyncCounts, SyncRun};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_store::sync_run::StartedRun;
use factory_store::{PgPool, StoreError, feature, sync_run, synced_work_item};

/// Where a sync writes to: Postgres in production, a fake in tests.
pub trait SyncStore: Sync {
    /// Records a run as running, unless one already is.
    fn start(&self) -> impl Future<Output = Result<StartedRun, StoreError>> + Send;
    fn last_succeeded_started_at(
        &self,
    ) -> impl Future<Output = Result<Option<DateTime<Utc>>, StoreError>> + Send;
    fn save(&self, synced: &SyncedWorkItem) -> impl Future<Output = Result<(), StoreError>> + Send;
    /// Records the features open at the source; every other stored feature becomes closed.
    fn save_open_features(
        &self,
        open: &[FeatureAtSource],
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn finish_succeeded(
        &self,
        run_id: i64,
        counts: SyncCounts,
    ) -> impl Future<Output = Result<SyncRun, StoreError>> + Send;
    fn finish_failed(
        &self,
        run_id: i64,
        message: &str,
    ) -> impl Future<Output = Result<SyncRun, StoreError>> + Send;
}

impl SyncStore for PgPool {
    async fn start(&self) -> Result<StartedRun, StoreError> {
        sync_run::start(self).await
    }

    async fn last_succeeded_started_at(&self) -> Result<Option<DateTime<Utc>>, StoreError> {
        sync_run::last_succeeded_started_at(self).await
    }

    async fn save(&self, synced: &SyncedWorkItem) -> Result<(), StoreError> {
        synced_work_item::save(self, synced).await
    }

    async fn save_open_features(&self, open: &[FeatureAtSource]) -> Result<(), StoreError> {
        feature::save_open(self, open).await
    }

    async fn finish_succeeded(
        &self,
        run_id: i64,
        counts: SyncCounts,
    ) -> Result<SyncRun, StoreError> {
        sync_run::finish_succeeded(self, run_id, counts).await
    }

    async fn finish_failed(&self, run_id: i64, message: &str) -> Result<SyncRun, StoreError> {
        sync_run::finish_failed(self, run_id, message).await
    }
}
