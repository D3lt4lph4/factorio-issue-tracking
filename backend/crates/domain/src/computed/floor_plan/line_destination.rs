use serde::Serialize;
use ts_rs::TS;

/// Where the items of a line go once they leave its last step.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum LineDestination {
    /// The items continue on another line, named by its key.
    Feeds { line_key: String },
    /// The items are finished; the text names the final state, for example `released`.
    EndsAt { final_state: String },
}
