use serde::Serialize;
use ts_rs::TS;

use crate::step::Step;
use crate::storage::Storage;

/// A process pipeline made of steps, for example functional requirements or development.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Line {
    /// The key of the line in the configuration file, for example `development`.
    pub key: String,
    pub name: String,
    pub steps: Vec<Step>,
    pub exits: Vec<Exit>,
    /// Where items wait before the first step until they are started; `None` when the line has none.
    pub storage: Option<Storage>,
    /// The label every work item of this line should carry, for example `cat::dev`; `None` when the line names none.
    pub category: Option<String>,
    pub destination: LineDestination,
}

/// Where the items of a line go once they leave its last step.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum LineDestination {
    /// The items continue on another line, named by its key.
    Feeds { line: String },
    /// The items are finished; the text names the final state, for example `released`.
    EndsAt { state: String },
}

/// A legitimate way out of a line that is not its last step, for example closed without development.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Exit {
    pub name: String,
    pub label: String,
}
