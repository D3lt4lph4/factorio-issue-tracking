use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use futures::future::BoxFuture;

use crate::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use crate::ports::repositories::repository_error::RepositoryError;

/// The work items copied from GitLab, each with what goes with it.
pub trait SyncedWorkItemRepository: Send + Sync {
    /// Every one, by the id of its work item. Its parts are loaded one kind after the other, and may be of different moments
    /// of a running sync: accepted for a display, by decision (`Decisions` in `model/tla/README.md`).
    fn all(&self) -> BoxFuture<'_, Result<Vec<SyncedWorkItem>, RepositoryError>>;

    /// The only way to change one: an action that saves a synced work item can change features with it.
    fn begin_transaction(
        &self,
    ) -> BoxFuture<'_, Result<Box<dyn CopyOfGitlabTransaction + '_>, RepositoryError>>;
}
