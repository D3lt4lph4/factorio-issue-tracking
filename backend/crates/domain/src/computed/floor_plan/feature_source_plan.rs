use serde::Serialize;
use ts_rs::TS;

/// How the work items of one feature are found in GitLab.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "FeatureSource")]
pub enum FeatureSourcePlan {
    Epic,
    LabelPrefix { label_prefix: String },
    Parent,
}
