/// How the work items of one feature are found in GitLab.
#[derive(Debug, Clone, PartialEq)]
pub enum FeatureSourcePlan {
    Epic,
    LabelPrefix { label_prefix: String },
    Parent,
}
