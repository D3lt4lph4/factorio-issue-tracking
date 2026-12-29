/// What tells in GitLab that several work items belong to one feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureSourceKind {
    Epic,
    /// A label that begins with a given text.
    LabelPrefix,
    Parent,
}
