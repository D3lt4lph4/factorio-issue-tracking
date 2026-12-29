/// The belonging of a work item to one feature, as found through the configured feature source. The synced work item that
/// holds it is the one that belongs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureMembership {
    /// What names the feature at its source.
    pub feature_id: String,
}
