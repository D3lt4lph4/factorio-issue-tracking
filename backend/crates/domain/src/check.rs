use serde::Serialize;
use ts_rs::TS;

/// A requirement on work items, for example that the title holds a task identifier.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Check {
    pub name: String,
    /// `all`, or the key of the one line the check applies to.
    pub applies_to: String,
    /// A regular expression the work item must match.
    pub pattern: String,
}
