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
const ISSUES_READ_AT_ONCE: usize = 8;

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
        .buffer_unordered(ISSUES_READ_AT_ONCE);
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
    async fn a_first_run_reads_everything_and_records_counts() {
        let source = FakeSource::with_issues(vec![issue(1), issue(2), issue(3)]);
        let store = FakeStore::default();
        let run = sync_now(&source, &store).await.unwrap();
        assert_eq!(run.state, SyncState::Succeeded);
        assert_eq!(
            run.counts,
            Some(SyncCounts {
                work_items: 3,
                label_changes: 3,
                merge_requests: 3
            })
        );
        assert!(run.finished_at.is_some());
        assert_eq!(source.since_asked.lock().unwrap().as_slice(), [None]);
        assert_eq!(store.saved_work_items.lock().unwrap().len(), 3);
    }

    #[tokio::test]
    async fn the_open_features_are_saved_after_the_issues() {
        let mut source = FakeSource::with_issues(vec![issue(1)]);
        source.open_features = Some(vec![open_feature("41"), open_feature("52")]);
        let store = FakeStore::default();
        let run = sync_now(&source, &store).await.unwrap();
        assert_eq!(run.state, SyncState::Succeeded);
        let saved = store.open_features_saved.lock().unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(
            saved[0]
                .iter()
                .map(|feature| feature.source_ref.as_str())
                .collect::<Vec<_>>(),
            ["41", "52"]
        );
        // The issue was saved before the open features were.
        assert_eq!(
            store
                .work_item_counts_before_open_features
                .lock()
                .unwrap()
                .as_slice(),
            [1]
        );
    }

    #[tokio::test]
    async fn a_source_that_tells_no_state_leaves_the_features_alone() {
        let source = FakeSource::with_issues(vec![issue(1)]);
        let store = FakeStore::default();
        sync_now(&source, &store).await.unwrap();
        assert!(store.open_features_saved.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn no_open_feature_at_all_is_still_saved_so_that_all_become_closed() {
        let mut source = FakeSource::with_issues(vec![]);
        source.open_features = Some(vec![]);
        let store = FakeStore::default();
        sync_now(&source, &store).await.unwrap();
        let saved = store.open_features_saved.lock().unwrap();
        assert_eq!(saved.len(), 1);
        assert!(saved[0].is_empty());
    }

    #[tokio::test]
    async fn the_next_run_reads_since_ten_minutes_before_the_start_of_the_last_succeeded_run() {
        let source = FakeSource::with_issues(vec![issue(1)]);
        let store = FakeStore::default();
        sync_now(&source, &store).await.unwrap();
        let first_start = store.sync_runs.lock().unwrap()[0].started_at;
        sync_now(&source, &store).await.unwrap();
        // A change the source served late to the first run is read again by the second.
        assert_eq!(
            source.since_asked.lock().unwrap().as_slice(),
            [None, Some(first_start - chrono::Duration::minutes(10))]
        );
    }

    #[tokio::test]
    async fn a_failed_read_records_the_run_as_failed_with_the_message() {
        let mut source = FakeSource::with_issues(vec![issue(1)]);
        source.fail_label_changes = true;
        let store = FakeStore::default();
        let run = sync_now(&source, &store).await.unwrap();
        assert_eq!(run.state, SyncState::Failed);
        assert!(run.error_message.unwrap().contains("read_api"));
        assert_eq!(run.counts, None);
    }

    #[tokio::test]
    async fn a_failed_run_does_not_move_the_since_instant() {
        let mut source = FakeSource::with_issues(vec![issue(1)]);
        source.fail_label_changes = true;
        let store = FakeStore::default();
        sync_now(&source, &store).await.unwrap();
        sync_now(&source, &store).await.unwrap();
        assert_eq!(source.since_asked.lock().unwrap().as_slice(), [None, None]);
    }

    #[tokio::test]
    async fn a_second_sync_while_one_runs_reports_the_running_one() {
        let source = FakeSource::with_issues(vec![issue(1)]);
        let store = FakeStore::default();
        let running = match store.start().await.unwrap() {
            SyncRunStart::Started(run) => run,
            SyncRunStart::AlreadyRunning(_) => panic!("nothing was running"),
        };
        let reported = sync_now(&source, &store).await.unwrap();
        assert_eq!(reported, running);
        assert_eq!(reported.state, SyncState::Running);
        // Nothing was read.
        assert!(source.since_asked.lock().unwrap().is_empty());
        assert_eq!(store.sync_runs.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn more_issues_than_are_read_at_once_are_all_saved() {
        let issues: Vec<_> = (1..=30).map(issue).collect();
        let source = FakeSource::with_issues(issues);
        let store = FakeStore::default();
        let run = sync_now(&source, &store).await.unwrap();
        assert_eq!(run.counts.unwrap().work_items, 30);
    }
}
