/// One work item belonging to one feature, as found through the configured feature source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeatureMembership {
    pub work_item_id: i64,
    pub feature_id: i64,
}
