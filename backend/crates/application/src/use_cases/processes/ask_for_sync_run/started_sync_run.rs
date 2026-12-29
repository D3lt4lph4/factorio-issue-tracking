use factory_domain::aggregates::sync_run::SyncRun;

use crate::sync_source::SyncSource;

/// A run noted as running, with what it copies from.
pub struct StartedSyncRun {
    pub sync_run: SyncRun,
    pub sync_source: SyncSource,
}
