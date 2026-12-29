use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;

use crate::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use crate::use_cases::processes::ask_for_sync_run::perform_sync_run::sync_error::SyncError;

/// Everything GitLab holds about this issue: with it, its label changes and merge requests, asked for together.
pub(super) async fn reading_of_issue(
    gitlab_reader: &dyn GitlabReader,
    issue: Issue,
) -> Result<ReadingOfWorkItem, SyncError> {
    let (label_changes, merge_requests): (Vec<LabelChange>, Vec<MergeRequest>) = futures::try_join!(
        gitlab_reader.label_changes(&issue.work_item),
        gitlab_reader.merge_requests(&issue.work_item)
    )?;
    Ok(ReadingOfWorkItem {
        work_item: issue.work_item,
        label_changes,
        merge_requests,
        features: issue.features,
    })
}
