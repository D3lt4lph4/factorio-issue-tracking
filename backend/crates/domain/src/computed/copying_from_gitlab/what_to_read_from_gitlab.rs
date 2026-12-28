use chrono::{DateTime, Utc};

use crate::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use crate::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use crate::aggregates::last_reading_of_gitlab::LastReadingOfGitlab;

/// The issues to ask one group or project for.
#[derive(Debug, Clone, PartialEq)]
pub struct IssuesToRead {
    pub gitlab_scope_part: GitlabScopePart,
    /// Only those updated at or after this instant; all of them when `None`.
    pub updated_since: Option<DateTime<Utc>>,
}

/// How far before the start of the last run that read a group or project a run reads it again. The source can serve a
/// change a few seconds late: a run that read just after it gets the old state, and without this overlap no later run
/// would ask for it again.
// lean: a fixed overlap, a change served more than ten minutes late is still lost; compare each issue's stored state if that happens.
const OVERLAP_MINUTES: i64 = 10;

/// Of each group or project what changed since shortly before it was last read. One never read, for example because the
/// configuration has just gained it, is read whole.
pub fn what_to_read_from_gitlab(
    gitlab_scope: &GitlabScope,
    last_readings_of_gitlab: &[LastReadingOfGitlab],
) -> Vec<IssuesToRead> {
    gitlab_scope
        .parts()
        .into_iter()
        .map(|gitlab_scope_part: GitlabScopePart| IssuesToRead {
            updated_since: last_readings_of_gitlab
                .iter()
                .find(|last_reading_of_gitlab: &&LastReadingOfGitlab| {
                    last_reading_of_gitlab.gitlab_scope_part == gitlab_scope_part
                })
                .map(|last_reading_of_gitlab: &LastReadingOfGitlab| {
                    last_reading_of_gitlab.last_read_at - chrono::Duration::minutes(OVERLAP_MINUTES)
                }),
            gitlab_scope_part,
        })
        .collect()
}
