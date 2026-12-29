use chrono::{DateTime, Utc};
use factory_domain::computed::place_of_work_item::stray_work_item::StrayWorkItem;
use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "StrayWorkItem")]
pub struct StrayWorkItemJson {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    /// Ids of the features the item belongs to; empty when none.
    #[ts(type = "Array<number>")]
    pub feature_ids: Vec<i64>,
    /// The key of the client the item belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client_key: Option<String>,
    /// All the labels of the item, to tell why it is where it is.
    pub labels: Vec<String>,
    /// When the item was last touched in GitLab.
    #[ts(type = "string")]
    pub updated_at: DateTime<Utc>,
}

impl From<StrayWorkItem> for StrayWorkItemJson {
    fn from(stray_work_item: StrayWorkItem) -> Self {
        let StrayWorkItem {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            feature_ids,
            client_key,
            labels,
            updated_at,
        }: StrayWorkItem = stray_work_item;
        Self {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            feature_ids,
            client_key,
            labels: labels
                .into_iter()
                .map(|label: Label| label.to_string())
                .collect(),
            updated_at,
        }
    }
}
