use crate::label::Label;

/// A tank beside a line for its work items set aside, as the owner writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct ParkedTank {
    pub name: String,
    pub label: Label,
}
