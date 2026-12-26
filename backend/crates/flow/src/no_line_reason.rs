//! Why no line holds a work item.

use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum NoLineReason {
    /// The work item carries the main label of no line.
    NoMainLabel,
    /// The work item carries these main labels, in the order of the lines, and the priority puts none before all the
    /// others: at least one of them is not in its list.
    MainLabelsWithoutPriority { main_labels: Vec<Label> },
    /// The restrictions of every line of this main label leave the work item out.
    NotTakenByLinesOfMainLabel { main_label: Label },
}
