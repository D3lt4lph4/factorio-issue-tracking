use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::last_reading_of_gitlab::LastReadingOfGitlab;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// Up to when each group and project was read.
pub trait LastReadingOfGitlabRepository: Send + Sync {
    /// `None` when no run ever read this group or project to its end.
    fn last_reading_of<'a>(
        &'a self,
        gitlab_scope_part: &'a GitlabScopePart,
    ) -> BoxFuture<'a, Result<Option<LastReadingOfGitlab>, RepositoryError>>;

    /// Replaces the last reading of the same group or project.
    fn save<'a>(
        &'a self,
        last_reading_of_gitlab: &'a LastReadingOfGitlab,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
}
