use crate::label::Label;

/// A way out of a line that is not its last step, as the owner writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Exit {
    pub name: String,
    pub label: Label,
}
