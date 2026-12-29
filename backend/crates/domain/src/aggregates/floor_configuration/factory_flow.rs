/// Which way the lines of a factory run. To the right, they are rows, one under the other: a factory of rows. Down or
/// up, they are columns, side by side: a factory of columns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FactoryFlow {
    #[default]
    Right,
    Down,
    Up,
}
