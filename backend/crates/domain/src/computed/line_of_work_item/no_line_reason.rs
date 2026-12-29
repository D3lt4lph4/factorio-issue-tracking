//! Why no line holds a work item.

use crate::label::Label;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoLineReason {
    /// The work item carries the main label of no line.
    NoMainLabel,
    /// The work item carries these main labels, in the order of the lines, and the priority puts none before all the
    /// others: at least one of them is not in its list.
    MainLabelsWithoutPriority { main_labels: Vec<Label> },
    /// The restrictions of every line of this main label leave the work item out.
    NotTakenByLinesOfMainLabel { main_label: Label },
}
