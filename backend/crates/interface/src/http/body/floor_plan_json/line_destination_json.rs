use factory_domain::computed::floor_plan::line_destination::LineDestination;
use serde::Serialize;
use ts_rs::TS;

/// Where the items of a line go once they leave its last step.
#[derive(Debug, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "LineDestination")]
pub enum LineDestinationJson {
    /// The items continue on another line, named by its key.
    Feeds { line_key: String },
    /// The items are finished; the text names the final state, for example `released`.
    EndsAt { final_state: String },
}

impl From<LineDestination> for LineDestinationJson {
    fn from(line_destination: LineDestination) -> Self {
        match line_destination {
            LineDestination::Feeds { line_key } => Self::Feeds { line_key },
            LineDestination::EndsAt { final_state } => Self::EndsAt { final_state },
        }
    }
}
