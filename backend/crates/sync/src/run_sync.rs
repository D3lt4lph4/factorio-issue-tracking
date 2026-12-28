use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_gitlab::{Issue, IssuesToRead};
use factory_postgres::StoreError;
use factory_postgres::sync_run::SyncRunStart;
use futures::{StreamExt, TryStreamExt};

use crate::issue_source::IssueSource;
use crate::sync_error::SyncError;
use crate::sync_store::SyncStore;

/// How many issues have their label events and merge requests fetched at once.
const MAX_ISSUE_COUNT_READ_AT_ONCE: usize = 8;

/// How far before the start of the last run that read a group or project a run reads it again. The source can serve a
/// change a few seconds late: a run that read just after it gets the old state, and without this overlap no later run
/// would ask for it again.
// lean: a fixed overlap, a change served more than ten minutes late is still lost; compare each issue's stored state if that happens.
const OVERLAP_MINUTES: i64 = 10;

/// Starts a run and performs it. When a run is already running, that one is returned and nothing starts.
pub async fn sync_now<S: IssueSource, T: SyncStore>(
    issue_source: &S,
    sync_store: &T,
) -> Result<SyncRun, StoreError> {
    match sync_store.start().await? {
        SyncRunStart::Started(sync_run) => run_sync(issue_source, sync_store, &sync_run).await,
        SyncRunStart::AlreadyRunning(sync_run) => Ok(sync_run),
    }
}

/// Performs the run `sync_run` (already recorded as running): reads what changed and which features are open, saves it,
/// and records the run as succeeded with counts or failed with the error message.
pub async fn run_sync<S: IssueSource, T: SyncStore>(
    issue_source: &S,
    sync_store: &T,
    sync_run: &SyncRun,
) -> Result<SyncRun, StoreError> {
    let sync_run_id: i64 = sync_run.id;
    tracing::info!("sync run {sync_run_id} started");
    match read_and_save(issue_source, sync_store, sync_run).await {
        Ok(sync_counts) => {
            tracing::info!(
                "sync run {sync_run_id} saved {} work items, {} label changes, {} merge requests",
                sync_counts.work_item_count,
                sync_counts.label_change_count,
                sync_counts.merge_request_count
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
    sync_run: &SyncRun,
) -> Result<SyncCounts, SyncError> {
    let gitlab_scope_parts: Vec<GitlabScopePart> = issue_source.gitlab_scope_parts();
    let issues_to_read: Vec<IssuesToRead> = issues_to_read(&gitlab_scope_parts, sync_store).await?;
    let issues: Vec<Issue> = issue_source.changed_issues(&issues_to_read).await?;
    let mut sync_counts: SyncCounts = SyncCounts::default();
    let mut synced_work_items = futures::stream::iter(issues)
        .map(|issue: Issue| read_synced_work_item(issue_source, issue))
        .buffer_unordered(MAX_ISSUE_COUNT_READ_AT_ONCE);
    while let Some(synced_work_item) = synced_work_items.try_next().await? {
        sync_store.save(&synced_work_item).await?;
        add_to_counts(&mut sync_counts, &synced_work_item);
    }
    // After the issues: saving an issue names its epic without a state.
    if let Some(open_features) = issue_source.open_features().await? {
        sync_store.save_open_features(&open_features).await?;
    }
    // Last: a run that fails before leaves every group and project to be read again from where it was.
    for gitlab_scope_part in &gitlab_scope_parts {
        sync_store
            .save_last_read_at(gitlab_scope_part, sync_run.started_at)
            .await?;
    }
    Ok(sync_counts)
}

/// Of each group or project what changed since shortly before it was last read. One never read, for example because the
/// configuration has just gained it, is read whole.
async fn issues_to_read<T: SyncStore>(
    gitlab_scope_parts: &[GitlabScopePart],
    sync_store: &T,
) -> Result<Vec<IssuesToRead>, StoreError> {
    let mut issues_to_read: Vec<IssuesToRead> = vec![];
    for gitlab_scope_part in gitlab_scope_parts {
        let last_read_at: Option<DateTime<Utc>> =
            sync_store.last_read_at(gitlab_scope_part).await?;
        issues_to_read.push(IssuesToRead {
            gitlab_scope_part: gitlab_scope_part.clone(),
            updated_since: last_read_at.map(|last_read_at: DateTime<Utc>| {
                last_read_at - chrono::Duration::minutes(OVERLAP_MINUTES)
            }),
        });
    }
    Ok(issues_to_read)
}

fn add_to_counts(sync_counts: &mut SyncCounts, synced_work_item: &SyncedWorkItem) {
    sync_counts.work_item_count += 1;
    sync_counts.label_change_count += synced_work_item.label_changes.len() as u32;
    sync_counts.merge_request_count += synced_work_item.merge_requests.len() as u32;
}

async fn read_synced_work_item<S: IssueSource>(
    issue_source: &S,
    issue: Issue,
) -> Result<SyncedWorkItem, SyncError> {
    let (label_changes, merge_requests): (Vec<LabelChange>, Vec<MergeRequest>) = futures::try_join!(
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
    use factory_domain::aggregates::sync_run::sync_state::SyncState;

    use chrono::{DateTime, Utc};

    use crate::test_fakes::{FakeSource, FakeStore, group, issue, open_feature};

    use super::*;
    use factory_domain::aggregates::feature::FeatureAtSource;
    use std::sync::MutexGuard;

    /// The places of the runs of a test among those of its store.
    const FIRST_RUN_INDEX: usize = 0;
    const SECOND_RUN_INDEX: usize = 1;
    const THIRD_RUN_INDEX: usize = 2;
    const ISSUE_COUNT: u32 = 3;

    /// A source of `ISSUE_COUNT` issues, each with one label change and one merge request.
    fn source_of_several_issues() -> FakeSource {
        FakeSource::with_issues((1..).map(issue).take(ISSUE_COUNT as usize).collect())
    }

    /// Per run, since when it read each group or project; `None` for one read whole.
    fn updated_since_by_run(fake_source: &FakeSource) -> Vec<Vec<Option<DateTime<Utc>>>> {
        let issues_to_read_by_run: MutexGuard<Vec<Vec<IssuesToRead>>> =
            fake_source.issues_to_read_by_run.lock().unwrap();
        issues_to_read_by_run
            .iter()
            .map(|issues_to_read: &Vec<IssuesToRead>| {
                issues_to_read
                    .iter()
                    .map(|issues_of_part: &IssuesToRead| issues_of_part.updated_since)
                    .collect()
            })
            .collect()
    }

    /// Ten minutes before the start of the run at this position among those of the store.
    fn overlap_start_before_run(fake_store: &FakeStore, run_index: usize) -> Option<DateTime<Utc>> {
        let started_at: DateTime<Utc> = fake_store.sync_runs.lock().unwrap()[run_index].started_at;
        let overlap: chrono::Duration = chrono::Duration::minutes(10);
        Some(started_at - overlap)
    }

    #[tokio::test]
    async fn a_first_run_reads_its_group_whole() {
        let fake_source: FakeSource = FakeSource::with_one_issue();
        sync_now(&fake_source, &FakeStore::default()).await.unwrap();
        assert_eq!(updated_since_by_run(&fake_source), [[None]]);
    }

    #[tokio::test]
    async fn a_first_run_saves_every_issue_it_reads() {
        let fake_store: FakeStore = FakeStore::default();
        sync_now(&source_of_several_issues(), &fake_store)
            .await
            .unwrap();
        let saved_synced_work_items: MutexGuard<Vec<SyncedWorkItem>> =
            fake_store.saved_synced_work_items.lock().unwrap();
        assert_eq!(saved_synced_work_items.len(), ISSUE_COUNT as usize);
    }

    #[tokio::test]
    async fn a_run_that_succeeds_is_recorded_as_finished_with_what_it_saved() {
        let sync_run: SyncRun = sync_now(&source_of_several_issues(), &FakeStore::default())
            .await
            .unwrap();
        assert_eq!(sync_run.state, SyncState::Succeeded);
        assert_eq!(
            sync_run.counts,
            Some(SyncCounts {
                work_item_count: ISSUE_COUNT,
                label_change_count: ISSUE_COUNT,
                merge_request_count: ISSUE_COUNT
            })
        );
        assert!(sync_run.finished_at.is_some());
    }

    const OPEN_FEATURE_SOURCE_REFS: [&str; 2] = ["41", "52"];

    /// Runs a sync of one issue from a source where the features `OPEN_FEATURE_SOURCE_REFS` are open.
    async fn store_synced_with_open_features() -> FakeStore {
        let fake_source: FakeSource = FakeSource {
            open_features_at_source: Some(OPEN_FEATURE_SOURCE_REFS.map(open_feature).to_vec()),
            ..FakeSource::with_one_issue()
        };
        let fake_store: FakeStore = FakeStore::default();
        let sync_run: SyncRun = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(sync_run.state, SyncState::Succeeded);
        fake_store
    }

    #[tokio::test]
    async fn the_features_open_at_the_source_are_saved_once() {
        let fake_store: FakeStore = store_synced_with_open_features().await;
        let saved_open_features_at_source: MutexGuard<Vec<Vec<FeatureAtSource>>> =
            fake_store.saved_open_features_at_source.lock().unwrap();
        assert_eq!(saved_open_features_at_source.len(), 1);
        let saved_source_refs: Vec<&str> = saved_open_features_at_source[0]
            .iter()
            .map(|feature_at_source: &FeatureAtSource| feature_at_source.source_ref.as_str())
            .collect();
        assert_eq!(saved_source_refs, OPEN_FEATURE_SOURCE_REFS);
    }

    #[tokio::test]
    async fn the_open_features_are_saved_after_the_issues() {
        let fake_store: FakeStore = store_synced_with_open_features().await;
        let saved_work_item_count: usize = 1;
        assert_eq!(
            fake_store
                .work_item_counts_before_open_features
                .lock()
                .unwrap()
                .as_slice(),
            [saved_work_item_count]
        );
    }

    #[tokio::test]
    async fn a_source_that_tells_no_state_leaves_the_features_alone() {
        let fake_source: FakeSource = FakeSource::with_one_issue();
        let fake_store: FakeStore = FakeStore::default();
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
        let mut fake_source: FakeSource = FakeSource::with_issues(vec![]);
        fake_source.open_features_at_source = Some(vec![]);
        let fake_store: FakeStore = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        let saved_open_features_at_source: MutexGuard<Vec<Vec<FeatureAtSource>>> =
            fake_store.saved_open_features_at_source.lock().unwrap();
        assert_eq!(saved_open_features_at_source.len(), 1);
        assert!(saved_open_features_at_source[0].is_empty());
    }

    #[tokio::test]
    async fn the_next_run_reads_a_group_since_ten_minutes_before_the_start_of_the_last_one() {
        let fake_source: FakeSource = FakeSource::with_one_issue();
        let fake_store: FakeStore = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        sync_now(&fake_source, &fake_store).await.unwrap();
        // A change the source served late to the first run is read again by the second.
        assert_eq!(
            updated_since_by_run(&fake_source),
            [
                [None],
                [overlap_start_before_run(&fake_store, FIRST_RUN_INDEX)]
            ]
        );
    }

    #[tokio::test]
    async fn a_group_the_configuration_gains_is_read_whole_beside_one_already_read() {
        let mut fake_source: FakeSource = FakeSource::with_one_issue();
        let fake_store: FakeStore = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        fake_source.gitlab_scope_parts.push(group("new-group"));
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(
            updated_since_by_run(&fake_source)[SECOND_RUN_INDEX],
            [overlap_start_before_run(&fake_store, FIRST_RUN_INDEX), None]
        );
    }

    #[tokio::test]
    async fn a_group_that_comes_back_is_read_since_the_last_run_that_read_it() {
        let mut fake_source: FakeSource = FakeSource::with_one_issue();
        let fake_store: FakeStore = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        fake_source.gitlab_scope_parts = vec![group("other-group")];
        sync_now(&fake_source, &fake_store).await.unwrap();
        fake_source.gitlab_scope_parts = vec![group("example-group")];
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(
            updated_since_by_run(&fake_source)[THIRD_RUN_INDEX],
            [overlap_start_before_run(&fake_store, FIRST_RUN_INDEX)]
        );
    }

    #[tokio::test]
    async fn a_failed_read_records_the_run_as_failed_with_the_message_and_no_counts() {
        let mut fake_source: FakeSource = FakeSource::with_one_issue();
        fake_source.fail_label_changes = true;
        let fake_store: FakeStore = FakeStore::default();
        let sync_run: SyncRun = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(sync_run.state, SyncState::Failed);
        assert!(sync_run.error_message.unwrap().contains("read_api"));
        assert_eq!(sync_run.counts, None);
    }

    #[tokio::test]
    async fn a_group_only_a_failed_run_read_is_read_whole_again() {
        let mut fake_source: FakeSource = FakeSource::with_one_issue();
        fake_source.fail_label_changes = true;
        let fake_store: FakeStore = FakeStore::default();
        sync_now(&fake_source, &fake_store).await.unwrap();
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(updated_since_by_run(&fake_source), [[None], [None]]);
    }

    /// A store where a run is already running, and that run.
    async fn store_with_running_sync_run() -> (FakeStore, SyncRun) {
        let fake_store: FakeStore = FakeStore::default();
        match fake_store.start().await.unwrap() {
            SyncRunStart::Started(sync_run) => (fake_store, sync_run),
            SyncRunStart::AlreadyRunning(_) => panic!("nothing was running"),
        }
    }

    #[tokio::test]
    async fn a_second_sync_while_one_runs_reports_the_running_one() {
        let fake_source: FakeSource = FakeSource::with_one_issue();
        let (fake_store, running_sync_run): (FakeStore, SyncRun) =
            store_with_running_sync_run().await;
        let reported_sync_run: SyncRun = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(reported_sync_run, running_sync_run);
        assert_eq!(reported_sync_run.state, SyncState::Running);
    }

    #[tokio::test]
    async fn a_second_sync_while_one_runs_does_nothing() {
        let fake_source: FakeSource = FakeSource::with_one_issue();
        let (fake_store, _): (FakeStore, SyncRun) = store_with_running_sync_run().await;
        sync_now(&fake_source, &fake_store).await.unwrap();
        assert!(updated_since_by_run(&fake_source).is_empty());
        assert_eq!(fake_store.sync_runs.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn more_issues_than_are_read_at_once_are_all_saved() {
        let issue_count: u32 = MAX_ISSUE_COUNT_READ_AT_ONCE as u32 + 1;
        let issues: Vec<Issue> = (1..).map(issue).take(issue_count as usize).collect();
        let fake_source: FakeSource = FakeSource::with_issues(issues);
        let fake_store: FakeStore = FakeStore::default();
        let sync_run: SyncRun = sync_now(&fake_source, &fake_store).await.unwrap();
        assert_eq!(sync_run.counts.unwrap().work_item_count, issue_count);
    }
}
