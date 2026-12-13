use factory_domain::feature::FeatureAtSource;
use factory_domain::work_item::WorkItem;

/// An issue read from GitLab, with the features it belongs to under the configured feature source.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub work_item: WorkItem,
    pub features: Vec<FeatureAtSource>,
}
