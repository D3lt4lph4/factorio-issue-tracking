use std::sync::Arc;

use factory_domain::aggregates::sync_run::SyncRun;

use crate::performed_sync_run::SyncRunPerformance;
use crate::sync_source::SyncSource;

/// A run noted as running, with all that performing it takes. The program counts as performing it until this is dropped.
pub struct StartedSyncRun {
    pub sync_run: SyncRun,
    pub sync_source: SyncSource,
    pub sync_run_performance: Arc<SyncRunPerformance>,
}
