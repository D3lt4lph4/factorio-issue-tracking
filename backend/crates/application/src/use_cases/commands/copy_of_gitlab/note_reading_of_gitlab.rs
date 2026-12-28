use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::last_reading_of_gitlab::LastReadingOfGitlab;
use factory_domain::aggregates::sync_run::SyncRun;

use crate::ports::repositories::last_reading_of_gitlab_repository::LastReadingOfGitlabRepository;
use crate::ports::repositories::repository_error::RepositoryError;

/// Notes that this group or project was read up to the start of the sync run.
pub async fn note_reading_of_gitlab(
    last_readings_of_gitlab: &dyn LastReadingOfGitlabRepository,
    gitlab_scope_part: GitlabScopePart,
    sync_run: &SyncRun,
) -> Result<(), RepositoryError> {
    last_readings_of_gitlab
        .save(&LastReadingOfGitlab {
            gitlab_scope_part,
            last_read_at: sync_run.started_at,
        })
        .await
}
