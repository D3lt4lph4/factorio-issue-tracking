use crate::aggregates::floor_configuration::feature_source_kind::FeatureSourceKind;

/// How features are found in GitLab, as the owner writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureSource {
    pub kind: FeatureSourceKind,
    /// The beginning of the labels that name a feature. Needed by the kind `LabelPrefix`, without effect on the others.
    pub label_prefix: Option<String>,
}
