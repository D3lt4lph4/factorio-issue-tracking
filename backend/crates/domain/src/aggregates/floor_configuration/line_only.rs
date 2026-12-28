use serde::Serialize;
use ts_rs::TS;

/// A restriction of a line: it tells lines of the same main label apart. It restricts at least one of the two.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LineOnly {
    /// The key of the client whose work items the line takes; `None` takes those of any client and of none.
    pub client: Option<String>,
    /// `Some(true)` takes only the work items created by e-mail, `Some(false)` only the others, `None` both.
    pub by_email: Option<bool>,
}
