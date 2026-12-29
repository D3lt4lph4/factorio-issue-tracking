use crate::label::Label;

/// A legitimate way out of a line that is not its last step, for example closed without development.
#[derive(Debug, Clone, PartialEq)]
pub struct ExitPlan {
    pub name: String,
    pub label: Label,
}
