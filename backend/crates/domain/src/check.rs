use serde::Serialize;
use ts_rs::TS;

/// What a check applies to when it is for every line, in place of the key of one.
pub const ALL_LINES: &str = "all";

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
