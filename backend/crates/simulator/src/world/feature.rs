/// A group of issues, served as an epic or as a label prefix according to the configured feature source.
#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    pub id: i64,
    pub title: String,
}
