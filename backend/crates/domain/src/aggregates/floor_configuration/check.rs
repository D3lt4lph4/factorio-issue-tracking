use crate::aggregates::floor_configuration::check_scope::CheckScope;

/// A requirement on work items, for example that the title holds a task identifier.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub name: String,
    pub applies_to: CheckScope,
    /// A regular expression the work item must match.
    pub pattern: String,
}
