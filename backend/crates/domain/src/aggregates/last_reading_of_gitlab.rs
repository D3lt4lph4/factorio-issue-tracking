use chrono::{DateTime, Utc};

use crate::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;

/// Up to when one group or project was read: the start of the last sync run that read it to the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastReadingOfGitlab {
    pub gitlab_scope_part: GitlabScopePart,
    pub last_read_at: DateTime<Utc>,
}
