use serde::Serialize;
use ts_rs::TS;

use crate::label::Label;

/// A legitimate way out of a line that is not its last step, for example closed without development.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, rename = "Exit")]
pub struct ExitPlan {
    pub name: String,
    pub label: Label,
}
