use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use serde::Serialize;
use ts_rs::TS;

/// How the work items of one feature are found in GitLab.
#[derive(Debug, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "FeatureSource")]
pub enum FeatureSourceJson {
    Epic,
    LabelPrefix { label_prefix: String },
    Parent,
}

impl From<FeatureSourcePlan> for FeatureSourceJson {
    fn from(feature_source_plan: FeatureSourcePlan) -> Self {
        match feature_source_plan {
            FeatureSourcePlan::Epic => Self::Epic,
            FeatureSourcePlan::LabelPrefix { label_prefix } => Self::LabelPrefix { label_prefix },
            FeatureSourcePlan::Parent => Self::Parent,
        }
    }
}
