use factory_domain::computed::line_of_work_item::no_line_reason::NoLineReason;
use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "NoLineReason")]
pub enum NoLineReasonJson {
    /// The work item carries the main label of no line.
    NoMainLabel,
    /// The work item carries these main labels, in the order of the lines, and the priority puts none before all the
    /// others: at least one of them is not in its list.
    MainLabelsWithoutPriority { main_labels: Vec<String> },
    /// The restrictions of every line of this main label leave the work item out.
    NotTakenByLinesOfMainLabel { main_label: String },
}

impl From<NoLineReason> for NoLineReasonJson {
    fn from(no_line_reason: NoLineReason) -> Self {
        match no_line_reason {
            NoLineReason::NoMainLabel => Self::NoMainLabel,
            NoLineReason::MainLabelsWithoutPriority { main_labels } => {
                Self::MainLabelsWithoutPriority {
                    main_labels: main_labels
                        .into_iter()
                        .map(|main_label: Label| main_label.to_string())
                        .collect(),
                }
            }
            NoLineReason::NotTakenByLinesOfMainLabel { main_label } => {
                Self::NotTakenByLinesOfMainLabel {
                    main_label: main_label.to_string(),
                }
            }
        }
    }
}
