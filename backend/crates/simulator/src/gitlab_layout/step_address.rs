/// One step of the configuration: its line, and its place on that line, both counted from 0 in file order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepAddress {
    pub line_index: usize,
    pub step_index: usize,
}
