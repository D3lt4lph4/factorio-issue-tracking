use serde::Serialize;
use ts_rs::TS;

use crate::label::Label;

/// A tank beside a line for its work items set aside: kept open, to be handled later. An open work item the line
/// holds is in it when it carries this label, whatever step or storage label it also carries; an item carrying the
/// labels of two tanks of the line is in the first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "ParkedTank")]
pub struct ParkedTankPlan {
    pub name: String,
    pub label: Label,
}
