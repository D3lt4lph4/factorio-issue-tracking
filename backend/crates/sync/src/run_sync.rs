use chrono::{DateTime, Utc};
use factory_domain::sync_run::{SyncCounts, SyncRun};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_gitlab::Issue;
use factory_store::StoreError;
use factory_store::sync_run::StartedRun;
use futures::{StreamExt, TryStreamExt};

use crate::issue_source::IssueSource;
use crate::sync_error::SyncError;
use crate::sync_store::SyncStore;

/// How many issues have their label events and merge requests fetched at once.
const CONCURRENCY: usize = 8;

/// How far before the start of the last succeeded run a run reads again. The source can serve a change a few seconds late:
/// a run that read just after it gets the old state, and without this overlap no later run would ask for it again.
// lean: a fixed overlap, a change served more than ten minutes late is still lost; compare each issue's stored state if that happens.
const OVERLAP_MINUTES: i64 = 10;

/// Starts a run and performs it. When a run is already running, that one is returned and nothing starts.
pub async fn sync_now<S: IssueSource, T: SyncStore>(
    source: &S,
    store: &T,
) -> Result<SyncRun, StoreError> {
    match store.start().await? {
        StartedRun::Started(run) => run_sync(source, store, run.id).await,
        StartedRun::AlreadyRunning(run) => Ok(run),
    }
}

/// Performs the run `run_id` (already recorded as running): reads what changed since shortly before the last
/// succeeded run and which features are open, saves it, and records the run as succeeded with counts or failed with the error message.
pub async fn run_sync<S: IssueSource, T: SyncStore>(
    source: &S,
    store: &T,
    run_id: i64,
) -> Result<SyncRun, StoreError> {
    match read_and_save(source, store).await {
        Ok(counts) => store.finish_succeeded(run_id, counts).await,
        Err(error) => store.finish_failed(run_id, &error.to_string()).await,
    }
}

async fn read_and_save<S: IssueSource, T: SyncStore>(
    source: &S,
    store: &T,
) -> Result<SyncCounts, SyncError> {
    let since: Option<DateTime<Utc>> = store
        .last_succeeded_started_at()
        .await?
        .map(|started_at| started_at - chrono::Duration::minutes(OVERLAP_MINUTES));
    let issues = source.changed_issues(since).await?;
    let mut counts = SyncCounts::default();
    let mut synced = futures::stream::iter(issues)
        .map(|issue| read_one(source, issue))
        .buffer_unordered(CONCURRENCY);
    while let Some(item) = synced.try_next().await? {
        store.save(&item).await?;
        counts.work_items += 1;
        counts.label_changes += item.label_changes.len() as u32;
        counts.merge_requests += item.merge_requests.len() as u32;
    }
    // After the issues: saving an issue names its epic without a state.
    if let Some(open) = source.open_features().await? {
        store.save_open_features(&open).await?;
    }
    Ok(counts)
}

async fn read_one<S: IssueSource>(source: &S, issue: Issue) -> Result<SyncedWorkItem, SyncError> {
    let (label_changes, merge_requests) = futures::try_join!(
        source.label_changes(&issue.work_item),
        source.merge_requests(&issue.work_item)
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
        assert_eq!(store.saved.lock().unwrap().len(), 3);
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
            store.saved_before_open_features.lock().unwrap().as_slice(),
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
        let first_start = store.runs.lock().unwrap()[0].started_at;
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
            StartedRun::Started(run) => run,
            StartedRun::AlreadyRunning(_) => panic!("nothing was running"),
        };
        let reported = sync_now(&source, &store).await.unwrap();
        assert_eq!(reported, running);
        assert_eq!(reported.state, SyncState::Running);
        // Nothing was read.
        assert!(source.since_asked.lock().unwrap().is_empty());
        assert_eq!(store.runs.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn more_issues_than_the_concurrency_are_all_saved() {
        let issues: Vec<_> = (1..=30).map(issue).collect();
        let source = FakeSource::with_issues(issues);
        let store = FakeStore::default();
        let run = sync_now(&source, &store).await.unwrap();
        assert_eq!(run.counts.unwrap().work_items, 30);
    }
}
