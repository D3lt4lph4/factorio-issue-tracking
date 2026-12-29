use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::check_scope::{ALL_LINES, CheckScope};
use serde::Serialize;
use ts_rs::TS;

/// A requirement on work items, for example that the title holds a task identifier.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Check")]
pub struct CheckJson {
    pub name: String,
    /// `all`, or the key of the one line the check applies to.
    pub applies_to: String,
    /// A regular expression the work item must match.
    pub pattern: String,
}

impl From<Check> for CheckJson {
    fn from(check: Check) -> Self {
        let Check {
            name,
            applies_to,
            pattern,
        }: Check = check;
        Self {
            name,
            applies_to: match applies_to {
                CheckScope::EveryLine => ALL_LINES.to_string(),
                CheckScope::OneLine { line_key } => line_key,
            },
            pattern,
        }
    }
}
