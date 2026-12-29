/// One work item belonging to one feature, as found through the configured feature source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureMembership {
    pub work_item_id: i64,
    /// What names the feature at its source.
    pub feature_id: String,
}
