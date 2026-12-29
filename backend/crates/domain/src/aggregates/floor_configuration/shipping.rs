/// What carries away the finished work items at the end of a line: the rocket of its own silo, or the train that
/// stops at its platform.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shipping {
    #[default]
    Rocket,
    Train,
}
