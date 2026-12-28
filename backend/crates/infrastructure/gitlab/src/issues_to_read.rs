use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;

/// The issues to ask one group or project for.
#[derive(Debug, Clone, PartialEq)]
pub struct IssuesToRead {
    pub gitlab_scope_part: GitlabScopePart,
    /// Only those updated at or after this instant; all of them when `None`.
    pub updated_since: Option<DateTime<Utc>>,
}
