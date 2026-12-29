use factory_domain::computed::progress_of_features::{FeatureProgress, StuckAt};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "FeatureProgress")]
pub struct FeatureProgressJson {
    #[ts(type = "number")]
    pub feature_id: i64,
    pub title: String,
    pub web_url: Option<String>,
    pub released_work_item_count: u32,
    /// Open member items: at a step, in a storage, in a parked tank, or on no line.
    pub open_work_item_count: u32,
    /// Of the open members, those not started: in a storage, in a parked tank, or on no line.
    pub not_started_work_item_count: u32,
    /// Set when a member on the floor is beyond twice its expected time: the step of the member with the worst ratio.
    pub stuck_at: Option<StuckAtJson>,
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "StuckAt")]
pub struct StuckAtJson {
    pub line_key: String,
    pub step_label: String,
}

impl From<FeatureProgress> for FeatureProgressJson {
    fn from(feature_progress: FeatureProgress) -> Self {
        let FeatureProgress {
            feature_id,
            title,
            web_url,
            released_work_item_count,
            open_work_item_count,
            not_started_work_item_count,
            stuck_at,
        }: FeatureProgress = feature_progress;
        Self {
            feature_id,
            title,
            web_url,
            released_work_item_count,
            open_work_item_count,
            not_started_work_item_count,
            stuck_at: stuck_at.map(StuckAtJson::from),
        }
    }
}

impl From<StuckAt> for StuckAtJson {
    fn from(stuck_at: StuckAt) -> Self {
        let StuckAt {
            line_key,
            step_label,
        }: StuckAt = stuck_at;
        Self {
            line_key,
            step_label: step_label.to_string(),
        }
    }
}
