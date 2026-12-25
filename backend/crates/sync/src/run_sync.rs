use chrono::{DateTime, Utc};
use factory_domain::sync_run::{SyncCounts, SyncRun};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_gitlab::Issue;
use factory_store::StoreError;
use factory_store::sync_run::SyncRunStart;
use futures::{StreamExt, TryStreamExt};

use crate::issue_source::IssueSource;
use crate::sync_error::SyncError;
use crate::sync_store::SyncStore;

/// How many issues have their label events and merge requests fetched at once.
const MAX_ISSUE_COUNT_READ_AT_ONCE: usize = 8;

/// How far before the start of the last succeeded run a run reads again. The source can serve a change a few seconds late:
/// a run that read just after it gets the old state, and without this overlap no later run would ask for it again.
// lean: a fixed overlap, a change served more than ten minutes late is still lost; compare each issue's stored state if that happens.
const OVERLAP_MINUTES: i64 = 10;

/// Starts a run and performs it. When a run is already running, that one is returned and nothing starts.
pub async fn sync_now<S: IssueSource, T: SyncStore>(
    issue_source: &S,
    sync_store: &T,
) -> Result<SyncRun, StoreError> {
    match sync_store.start().await? {
        SyncRunStart::Started(sync_run) => run_sync(issue_source, sync_store, sync_run.id).await,
        SyncRunStart::AlreadyRunning(sync_run) => Ok(sync_run),
    }
}

/// Performs the run `sync_run_id` (already recorded as running): reads what changed since shortly before the last
/// succeeded run and which features are open, saves it, and records the run as succeeded with counts or failed with the error message.
pub async fn run_sync<S: IssueSource, T: SyncStore>(
    issue_source: &S,
    sync_store: &T,
    sync_run_id: i64,
) -> Result<SyncRun, StoreError> {
    tracing::info!("sync run {sync_run_id} started");
    match read_and_save(issue_source, sync_store).await {
        Ok(sync_counts) => {
            tracing::info!(
                "sync run {sync_run_id} saved {} work items, {} label changes, {} merge requests",
                sync_counts.work_items,
                sync_counts.label_changes,
                sync_counts.merge_requests
            );
            sync_store.finish_succeeded(sync_run_id, sync_counts).await
        }
        Err(sync_error) => {
            // Before recording it: if that fails too, the log still tells why the run failed.
            tracing::error!("sync run {sync_run_id} failed: {sync_error}");
            sync_store
                .finish_failed(sync_run_id, &sync_error.to_string())
                .await
        }
    }
}

async fn read_and_save<S: IssueSource, T: SyncStore>(
    issue_source: &S,
    sync_store: &T,
) -> Result<SyncCounts, SyncError> {
    let since: Option<DateTime<Utc>> = sync_store
        .last_succeeded_started_at()
        .await?
        .map(|started_at| started_at - chrono::Duration::minutes(OVERLAP_MINUTES));
    let issues = issue_source.changed_issues(since).await?;
    let mut sync_counts = SyncCounts::default();
    let mut synced_work_items = futures::stream::iter(issues)
        .map(|issue| read_synced_work_item(issue_source, issue))
        .buffer_unordered(MAX_ISSUE_COUNT_READ_AT_ONCE);
    while let Some(synced_work_item) = synced_work_items.try_next().await? {
        sync_store.save(&synced_work_item).await?;
        add_to_counts(&mut sync_counts, &synced_work_item);
    }
    // After the issues: saving an issue names its epic without a state.
    if let Some(open_features) = issue_source.open_features().await? {
        sync_store.save_open_features(&open_features).await?;
    }
    Ok(sync_counts)
}

fn add_to_counts(sync_counts: &mut SyncCounts, synced_work_item: &SyncedWorkItem) {
    sync_counts.work_items += 1;
    sync_counts.label_changes += synced_work_item.label_changes.len() as u32;
    sync_counts.merge_requests += synced_work_item.merge_requests.len() as u32;
}

async fn read_synced_work_item<S: IssueSource>(
    issue_source: &S,
    issue: Issue,
) -> Result<SyncedWorkItem, SyncError> {
    let (label_changes, merge_requests) = futures::try_join!(
        issue_source.label_changes(&issue.work_item),
        issue_source.merge_requests(&issue.work_item)
    )?;
    Ok(SyncedWorkItem {
        work_item: issue.work_item,
        features: issue.features,
        label_changes,
        merge_requests,
    })
}

#[cfg(test)]
mod tests {
    use factory_domain::sync_run::SyncState;

    use crate::test_fakes::{FakeSource, FakeStore, issue, open_feature};

    use super::*;

    #[tokio::test]
    async fn a_first_run_reads_everything() {
        let fake_source = FakeSource::with_issues(vec![issue(1), issue(2), issue(3)]);
        let fake_store = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(fake_source.since_asked.lock().unwrap().as_slice(), [None]);
        let saved_synced_work_items = fake_store.saved_synced_work_items.lock().unwrap();
        assert_eq!(saved_synced_work_items.len(), 3);
    }

    #[tokio::test]
    async fn a_run_that_succeeds_records_what_it_saved() {
        let fake_source = FakeSource::with_issues(vec![issue(1), issue(2), issue(3)]);
        let sync_run = sync_now(&fake_source, &FakeStore::default()).await.unwrap();
        assert_eq!(sync_run.state, SyncState::Succeeded);
        assert_eq!(
            sync_run.counts,
            Some(SyncCounts {
                work_items: 3,
                label_changes: 3,
                merge_requests: 3
            })
        );
        assert!(sync_run.finished_at.is_some());
    }

    /// Runs a sync of one issue from a source where the features 41 and 52 are open.
    async fn store_synced_with_open_features() -> FakeStore {
        let fake_source = FakeSource {
            open_features_at_source: Some(vec![open_feature("41"), open_feature("52")]),
            ..FakeSource::with_issues(vec![issue(1)])
        };
        let fake_store = FakeStore::default();
        let sync_run = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(sync_run.state, SyncState::Succeeded);
        fake_store
    }

    #[tokio::test]
    async fn the_features_open_at_the_source_are_saved_once() {
        let fake_store = store_synced_with_open_features().await;
        let saved_open_features_at_source =
            fake_store.saved_open_features_at_source.lock().unwrap();
        assert_eq!(saved_open_features_at_source.len(), 1);
        let saved_source_refs: Vec<_> = saved_open_features_at_source[0]
            .iter()
            .map(|feature_at_source| feature_at_source.source_ref.as_str())
            .collect();
        assert_eq!(saved_source_refs, ["41", "52"]);
    }

    #[tokio::test]
    async fn the_open_features_are_saved_after_the_issues() {
        let fake_store = store_synced_with_open_features().await;
        assert_eq!(
            fake_store
                .work_item_counts_before_open_features
                .lock()
                .unwrap()
                .as_slice(),
            [1]
        );
    }

    #[tokio::test]
    async fn a_source_that_tells_no_state_leaves_the_features_alone() {
        let fake_source = FakeSource::with_issues(vec![issue(1)]);
        let fake_store = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert!(
            fake_store
                .saved_open_features_at_source
                .lock()
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn no_open_feature_at_all_is_still_saved_so_that_all_become_closed() {
        let mut fake_source = FakeSource::with_issues(vec![]);
        fake_source.open_features_at_source = Some(vec![]);
        let fake_store = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        let saved_open_features_at_source =
            fake_store.saved_open_features_at_source.lock().unwrap();
        assert_eq!(saved_open_features_at_source.len(), 1);
        assert!(saved_open_features_at_source[0].is_empty());
    }

    #[tokio::test]
    async fn the_next_run_reads_since_ten_minutes_before_the_start_of_the_last_succeeded_run() {
        let fake_source = FakeSource::with_issues(vec![issue(1)]);
        let fake_store = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        let first_start = fake_store.sync_runs.lock().unwrap()[0].started_at;
        sync_now(&fake_source, &fake_store).await.unwrap();
        // A change the source served late to the first run is read again by the second.
        assert_eq!(
            fake_source.since_asked.lock().unwrap().as_slice(),
            [None, Some(first_start - chrono::Duration::minutes(10))]
        );
    }

    #[tokio::test]
    async fn a_failed_read_records_the_run_as_failed_with_the_message() {
        let mut fake_source = FakeSource::with_issues(vec![issue(1)]);
        fake_source.fail_label_changes = true;
        let fake_store = FakeStore::default();
        let sync_run = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(sync_run.state, SyncState::Failed);
        assert!(sync_run.error_message.unwrap().contains("read_api"));
        assert_eq!(sync_run.counts, None);
    }

    #[tokio::test]
    async fn a_failed_run_does_not_move_the_since_instant() {
        let mut fake_source = FakeSource::with_issues(vec![issue(1)]);
        fake_source.fail_label_changes = true;
        let fake_store = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(
            fake_source.since_asked.lock().unwrap().as_slice(),
            [None, None]
        );
    }

    /// A store where a run is already running, and that run.
    async fn store_with_running_sync_run() -> (FakeStore, SyncRun) {
        let fake_store = FakeStore::default();
        match fake_store.start().await.unwrap() {
            SyncRunStart::Started(sync_run) => (fake_store, sync_run),
            SyncRunStart::AlreadyRunning(_) => panic!("nothing was running"),
        }
    }

    #[tokio::test]
    async fn a_second_sync_while_one_runs_reports_the_running_one() {
        let fake_source = FakeSource::with_issues(vec![issue(1)]);
        let (fake_store, running_sync_run) = store_with_running_sync_run().await;
        let reported_sync_run = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(reported_sync_run, running_sync_run);
        assert_eq!(reported_sync_run.state, SyncState::Running);
    }

    #[tokio::test]
    async fn a_second_sync_while_one_runs_does_nothing() {
        let fake_source = FakeSource::with_issues(vec![issue(1)]);
        let (fake_store, _) = store_with_running_sync_run().await;
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert!(fake_source.since_asked.lock().unwrap().is_empty());
        assert_eq!(fake_store.sync_runs.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn more_issues_than_are_read_at_once_are_all_saved() {
        let issues: Vec<_> = (1..=30).map(issue).collect();
        let fake_source = FakeSource::with_issues(issues);
        let fake_store = FakeStore::default();
        let sync_run = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(sync_run.counts.unwrap().work_items, 30);
    }
}
