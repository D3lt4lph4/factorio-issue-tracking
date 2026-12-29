use crate::label::Label;

/// The tank before the first step of a line, where the work items not started wait, as the owner writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Storage {
    pub name: String,
    pub label: Label,
    /// `None` when left out: no limit.
    pub capacity: Option<u32>,
    /// The beginning of the labels that give the priority of a stored work item; `None` when left out: the usual one.
    pub priority_prefix: Option<String>,
}
