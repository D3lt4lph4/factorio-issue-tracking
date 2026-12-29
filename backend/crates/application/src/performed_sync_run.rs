use std::sync::{Arc, Weak};

use futures::lock::{Mutex, MutexGuard};

/// The sync run that this program is performing, if any. Only its memory holds it: a run that the database notes as running
/// and that is not this one is interrupted, and nobody will end it.
#[derive(Default)]
pub struct PerformedSyncRun(Mutex<Weak<SyncRunPerformance>>);

/// What who performs a sync run holds for as long as it does. Once it is dropped, by the end of the task or by its panic,
/// the program no longer performs the run.
pub struct SyncRunPerformance {
    sync_run_id: i64,
}

/// The performed run, which nobody else can look at nor replace meanwhile.
pub struct LockedPerformedSyncRun<'a>(MutexGuard<'a, Weak<SyncRunPerformance>>);

impl PerformedSyncRun {
    /// Waits until nobody else holds it.
    pub async fn lock(&self) -> LockedPerformedSyncRun<'_> {
        LockedPerformedSyncRun(self.0.lock().await)
    }
}

impl LockedPerformedSyncRun<'_> {
    pub fn is(&self, sync_run_id: i64) -> bool {
        self.0
            .upgrade()
            .is_some_and(|performance: Arc<SyncRunPerformance>| {
                performance.sync_run_id == sync_run_id
            })
    }

    /// The program performs this run from now on, until what is returned is dropped.
    pub fn begin(&mut self, sync_run_id: i64) -> Arc<SyncRunPerformance> {
        let performance: Arc<SyncRunPerformance> = Arc::new(SyncRunPerformance { sync_run_id });
        *self.0 = Arc::downgrade(&performance);
        performance
    }
}
