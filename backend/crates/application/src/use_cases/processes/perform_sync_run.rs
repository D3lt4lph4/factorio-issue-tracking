mod reading_of_issue;
mod recorded_end;
pub mod sync_error;
#[cfg(test)]
pub(super) mod test_fakes;

use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::last_reading_of_gitlab::LastReadingOfGitlab;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::{
    IssuesToRead, what_to_read_from_gitlab,
};
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use futures::{StreamExt, TryStreamExt};

use crate::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use crate::ports::machine::pause::Pause;
use crate::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use crate::ports::repositories::last_reading_of_gitlab_repository::LastReadingOfGitlabRepository;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::sync_source::SyncSource;
use crate::use_cases::commands::copy_of_gitlab::note_reading_of_gitlab::note_reading_of_gitlab;
use crate::use_cases::commands::copy_of_gitlab::save_open_features::save_open_features;
use crate::use_cases::commands::copy_of_gitlab::save_synced_work_item::save_synced_work_item;
use crate::use_cases::commands::sync_runs::end_sync_run::SyncRunEnd;
use crate::use_cases::processes::ask_for_sync_run::StartedSyncRun;
use crate::use_cases::processes::perform_sync_run::reading_of_issue::reading_of_issue;
use crate::use_cases::processes::perform_sync_run::recorded_end::recorded_end;
use crate::use_cases::processes::perform_sync_run::sync_error::SyncError;

/// How many issues have their label events and merge requests fetched at once.
const MAX_ISSUE_COUNT_READ_AT_ONCE: usize = 8;

/// Performs a run that has started: reads what changed and which features are open, saves it, and records the run as
/// succeeded with counts or failed with the error message. An error means that the end could not be recorded, at any try:
/// the run is noted as running and nothing performs it any more, until the next sync asked for marks it as failed.
pub async fn perform_sync_run(
    started_sync_run: StartedSyncRun,
    copy_of_gitlab_repositories: &CopyOfGitlabRepositories,
    pause: &dyn Pause,
) -> Result<SyncRun, RepositoryError> {
    let sync_run: &SyncRun = &started_sync_run.sync_run;
    let sync_run_id: i64 = sync_run.id;
    tracing::info!("sync run {sync_run_id} started");
    let sync_run_end: SyncRunEnd = match read_and_save(
        &started_sync_run.sync_source,
        copy_of_gitlab_repositories,
        sync_run,
    )
    .await
    {
        Ok(sync_counts) => {
            tracing::info!(
                "sync run {sync_run_id} saved {} work items, {} label changes, {} merge requests",
                sync_counts.work_item_count,
                sync_counts.label_change_count,
                sync_counts.merge_request_count
            );
            SyncRunEnd::Succeeded(sync_counts)
        }
        Err(sync_error) => {
            // Before recording it: if that fails too, the log still tells why the run failed.
            tracing::error!("sync run {sync_run_id} failed: {sync_error}");
            SyncRunEnd::Failed {
                error_message: sync_error.to_string(),
            }
        }
    };
    recorded_end(
        copy_of_gitlab_repositories.sync_runs.as_ref(),
        pause,
        sync_run_id,
        sync_run_end,
    )
    .await
}

async fn read_and_save(
    sync_source: &SyncSource,
    copy_of_gitlab_repositories: &CopyOfGitlabRepositories,
    sync_run: &SyncRun,
) -> Result<SyncCounts, SyncError> {
    let gitlab_reader: &dyn GitlabReader = sync_source.gitlab_reader.as_ref();
    let gitlab_scope: &GitlabScope = &sync_source.floor_plan.gitlab;
    let feature_source: &FeatureSourcePlan = &sync_source.floor_plan.feature_source;
    let last_readings_of_gitlab: Vec<LastReadingOfGitlab> = last_readings_of_gitlab(
        gitlab_scope,
        copy_of_gitlab_repositories.last_readings_of_gitlab.as_ref(),
    )
    .await?;
    let issues_to_read: Vec<IssuesToRead> =
        what_to_read_from_gitlab(gitlab_scope, &last_readings_of_gitlab);
    let issues: Vec<Issue> = gitlab_reader
        .changed_issues(&issues_to_read, feature_source)
        .await?;
    let mut sync_counts: SyncCounts = SyncCounts::default();
    let mut readings_of_work_items = futures::stream::iter(issues)
        .map(|issue: Issue| reading_of_issue(gitlab_reader, issue))
        .buffer_unordered(MAX_ISSUE_COUNT_READ_AT_ONCE);
    while let Some(reading_of_work_item) = readings_of_work_items.try_next().await? {
        save_synced_work_item(
            copy_of_gitlab_repositories.synced_work_items.as_ref(),
            &reading_of_work_item,
        )
        .await?;
        add_to_counts(&mut sync_counts, &reading_of_work_item);
    }
    // After the issues: saving an issue names its epic without a state.
    if let Some(open_features) = gitlab_reader
        .open_features(gitlab_scope, feature_source)
        .await?
    {
        save_open_features(
            copy_of_gitlab_repositories.features.as_ref(),
            &open_features,
        )
        .await?;
    }
    // Last: a run that fails before leaves every group and project to be read again from where it was.
    for gitlab_scope_part in gitlab_scope.parts() {
        note_reading_of_gitlab(
            copy_of_gitlab_repositories.last_readings_of_gitlab.as_ref(),
            gitlab_scope_part,
            sync_run,
        )
        .await?;
    }
    Ok(sync_counts)
}

/// Of the groups and projects of this scope, those read before.
async fn last_readings_of_gitlab(
    gitlab_scope: &GitlabScope,
    last_reading_of_gitlab_repository: &dyn LastReadingOfGitlabRepository,
) -> Result<Vec<LastReadingOfGitlab>, RepositoryError> {
    let mut last_readings_of_gitlab: Vec<LastReadingOfGitlab> = vec![];
    for gitlab_scope_part in gitlab_scope.parts() {
        let last_reading_of_gitlab: Option<LastReadingOfGitlab> = last_reading_of_gitlab_repository
            .last_reading_of(&gitlab_scope_part)
            .await?;
        last_readings_of_gitlab.extend(last_reading_of_gitlab);
    }
    Ok(last_readings_of_gitlab)
}

fn add_to_counts(sync_counts: &mut SyncCounts, reading_of_work_item: &ReadingOfWorkItem) {
    sync_counts.work_item_count += 1;
    sync_counts.label_change_count += reading_of_work_item.label_changes.len() as u32;
    sync_counts.merge_request_count += reading_of_work_item.merge_requests.len() as u32;
}

#[cfg(test)]
mod tests {
    use factory_domain::aggregates::sync_run::sync_state::SyncState;

    use chrono::{DateTime, Utc};

    use crate::use_cases::processes::perform_sync_run::test_fakes::{
        FakeGitlab, FakeStore, asked_sync, issue, merge_request_of, open_feature, perform,
        sync_of_example_group, sync_of_groups,
    };

    use super::*;
    use crate::use_cases::processes::ask_for_sync_run::AskedSync;
    use factory_domain::aggregates::feature::Feature;
    use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
    use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
    use std::sync::{Arc, MutexGuard};
    use std::time::Duration;

    /// The places of the runs of a test among those of its store.
    const FIRST_RUN_INDEX: usize = 0;
    const SECOND_RUN_INDEX: usize = 1;
    const THIRD_RUN_INDEX: usize = 2;
    const ISSUE_COUNT: u32 = 3;

    /// A GitLab of `ISSUE_COUNT` issues, each with one label change and one merge request.
    fn gitlab_of_several_issues() -> Arc<FakeGitlab> {
        Arc::new(FakeGitlab::with_issues(
            (1..).map(issue).take(ISSUE_COUNT as usize).collect(),
        ))
    }

    /// Per run, since when it read each group or project; `None` for one read whole.
    fn updated_since_by_run(fake_gitlab: &FakeGitlab) -> Vec<Vec<Option<DateTime<Utc>>>> {
        let issues_to_read_by_run: MutexGuard<Vec<Vec<IssuesToRead>>> =
            fake_gitlab.issues_to_read_by_run.lock().unwrap();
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
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_one_issue());
        sync_of_example_group(&fake_gitlab, &Arc::default()).await;
        assert_eq!(updated_since_by_run(&fake_gitlab), [[None]]);
    }

    #[tokio::test]
    async fn a_first_run_saves_every_issue_it_reads() {
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&gitlab_of_several_issues(), &fake_store).await;
        let saved_synced_work_items: MutexGuard<Vec<SyncedWorkItem>> =
            fake_store.saved_synced_work_items.lock().unwrap();
        assert_eq!(saved_synced_work_items.len(), ISSUE_COUNT as usize);
    }

    #[tokio::test]
    async fn each_work_item_is_saved_with_the_merge_request_gitlab_relates_to_its_issue() {
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&gitlab_of_several_issues(), &fake_store).await;
        let saved_synced_work_items: MutexGuard<Vec<SyncedWorkItem>> =
            fake_store.saved_synced_work_items.lock().unwrap();
        for saved_synced_work_item in saved_synced_work_items.iter() {
            assert_eq!(
                saved_synced_work_item.merge_requests,
                [merge_request_of(&saved_synced_work_item.work_item)]
            );
        }
    }

    #[tokio::test]
    async fn a_run_that_succeeds_is_recorded_as_finished_with_what_it_saved() {
        let sync_run: SyncRun =
            sync_of_example_group(&gitlab_of_several_issues(), &Arc::default()).await;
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

    const OPEN_FEATURE_IDS: [&str; 2] = ["41", "52"];

    /// Runs a sync of one issue from a source where the features `OPEN_FEATURE_IDS` are open.
    async fn store_synced_with_open_features() -> Arc<FakeStore> {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab {
            open_features: Some(OPEN_FEATURE_IDS.map(open_feature).to_vec()),
            ..FakeGitlab::with_one_issue()
        });
        let fake_store: Arc<FakeStore> = Arc::default();
        let sync_run: SyncRun = sync_of_example_group(&fake_gitlab, &fake_store).await;
        assert_eq!(sync_run.state, SyncState::Succeeded);
        fake_store
    }

    #[tokio::test]
    async fn the_features_open_at_the_source_are_saved_once() {
        let fake_store: Arc<FakeStore> = store_synced_with_open_features().await;
        let saved_open_features: MutexGuard<Vec<Vec<Feature>>> =
            fake_store.saved_open_features.lock().unwrap();
        assert_eq!(saved_open_features.len(), 1);
        let saved_feature_ids: Vec<&str> = saved_open_features[0]
            .iter()
            .map(|feature: &Feature| feature.id.as_str())
            .collect();
        assert_eq!(saved_feature_ids, OPEN_FEATURE_IDS);
    }

    #[tokio::test]
    async fn the_open_features_are_saved_after_the_issues() {
        let fake_store: Arc<FakeStore> = store_synced_with_open_features().await;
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
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_one_issue());
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        assert!(fake_store.saved_open_features.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn no_open_feature_at_all_is_still_saved_so_that_all_become_closed() {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab {
            open_features: Some(vec![]),
            ..FakeGitlab::with_issues(vec![])
        });
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        let saved_open_features: MutexGuard<Vec<Vec<Feature>>> =
            fake_store.saved_open_features.lock().unwrap();
        assert_eq!(saved_open_features.len(), 1);
        assert!(saved_open_features[0].is_empty());
    }

    #[tokio::test]
    async fn the_next_run_reads_a_group_since_ten_minutes_before_the_start_of_the_last_one() {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_one_issue());
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        // A change the source served late to the first run is read again by the second.
        assert_eq!(
            updated_since_by_run(&fake_gitlab),
            [
                [None],
                [overlap_start_before_run(&fake_store, FIRST_RUN_INDEX)]
            ]
        );
    }

    #[tokio::test]
    async fn a_group_the_configuration_gains_is_read_whole_beside_one_already_read() {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_one_issue());
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        sync_of_groups(&fake_gitlab, &fake_store, &["example-group", "new-group"]).await;
        assert_eq!(
            updated_since_by_run(&fake_gitlab)[SECOND_RUN_INDEX],
            [overlap_start_before_run(&fake_store, FIRST_RUN_INDEX), None]
        );
    }

    #[tokio::test]
    async fn a_group_that_comes_back_is_read_since_the_last_run_that_read_it() {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_one_issue());
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        sync_of_groups(&fake_gitlab, &fake_store, &["other-group"]).await;
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        assert_eq!(
            updated_since_by_run(&fake_gitlab)[THIRD_RUN_INDEX],
            [overlap_start_before_run(&fake_store, FIRST_RUN_INDEX)]
        );
    }

    #[tokio::test]
    async fn a_run_reads_the_groups_of_the_configuration_it_started_with_when_another_is_saved_meanwhile()
     {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_one_issue());
        let fake_store: Arc<FakeStore> = Arc::default();
        fake_store.save_configuration_reading_groups(&["group-at-start"]);
        let AskedSync::Started(started_sync_run): AskedSync =
            asked_sync(&fake_gitlab, &fake_store).await
        else {
            panic!("nothing was running");
        };
        fake_store.save_configuration_reading_groups(&["group-saved-meanwhile"]);
        perform(*started_sync_run, &fake_store).await.unwrap();
        let read_scope_parts: Vec<GitlabScopePart> = fake_store
            .last_read_at_by_scope_part
            .lock()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(
            read_scope_parts,
            [GitlabScopePart::Group {
                path: "group-at-start".to_string()
            }]
        );
    }

    #[tokio::test]
    async fn a_failed_read_records_the_run_as_failed_with_the_message_and_no_counts() {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab {
            fail_label_changes: true,
            ..FakeGitlab::with_one_issue()
        });
        let fake_store: Arc<FakeStore> = Arc::default();
        let sync_run: SyncRun = sync_of_example_group(&fake_gitlab, &fake_store).await;
        assert_eq!(sync_run.state, SyncState::Failed);
        assert!(sync_run.error_message.unwrap().contains("read_api"));
        assert_eq!(sync_run.counts, None);
    }

    #[tokio::test]
    async fn a_group_only_a_failed_run_read_is_read_whole_again() {
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab {
            fail_label_changes: true,
            ..FakeGitlab::with_one_issue()
        });
        let fake_store: Arc<FakeStore> = Arc::default();
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        sync_of_example_group(&fake_gitlab, &fake_store).await;
        assert_eq!(updated_since_by_run(&fake_gitlab), [[None], [None]]);
    }

    #[tokio::test]
    async fn an_end_that_the_database_refuses_once_is_recorded_at_the_next_try() {
        let fake_store: Arc<FakeStore> = Arc::default();
        *fake_store.refused_end_count.lock().unwrap() = 1;
        let sync_run: SyncRun =
            sync_of_example_group(&gitlab_of_several_issues(), &fake_store).await;
        assert_eq!(sync_run.state, SyncState::Succeeded);
        assert_eq!(sync_run.counts.unwrap().work_item_count, ISSUE_COUNT);
    }

    #[tokio::test]
    async fn each_new_try_to_record_an_end_comes_after_a_longer_pause() {
        let fake_store: Arc<FakeStore> = Arc::default();
        let refused_try_count: usize = 3;
        *fake_store.refused_end_count.lock().unwrap() = refused_try_count;
        sync_of_example_group(&gitlab_of_several_issues(), &fake_store).await;
        let pauses: MutexGuard<Vec<Duration>> = fake_store.pauses.lock().unwrap();
        assert_eq!(pauses.len(), refused_try_count);
        assert!(pauses.is_sorted(), "{pauses:?}");
    }

    #[tokio::test]
    async fn more_issues_than_are_read_at_once_are_all_saved() {
        let issue_count: u32 = MAX_ISSUE_COUNT_READ_AT_ONCE as u32 + 1;
        let issues: Vec<Issue> = (1..).map(issue).take(issue_count as usize).collect();
        let fake_gitlab: Arc<FakeGitlab> = Arc::new(FakeGitlab::with_issues(issues));
        let fake_store: Arc<FakeStore> = Arc::default();
        let sync_run: SyncRun = sync_of_example_group(&fake_gitlab, &fake_store).await;
        assert_eq!(sync_run.counts.unwrap().work_item_count, issue_count);
    }
}
