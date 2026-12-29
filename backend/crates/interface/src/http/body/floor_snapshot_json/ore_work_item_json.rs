use factory_domain::computed::ore_patches::ore_work_item::OreWorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::no_line_reason_json::NoLineReasonJson;
use crate::http::body::floor_snapshot_json::stray_work_item_json::StrayWorkItemJson;

/// An open work item that no line holds, with the reason why.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "OreWorkItem")]
pub struct OreWorkItemJson {
    #[serde(flatten)]
    pub stray_work_item: StrayWorkItemJson,
    pub no_line_reason: NoLineReasonJson,
}

impl From<OreWorkItem> for OreWorkItemJson {
    fn from(ore_work_item: OreWorkItem) -> Self {
        let OreWorkItem {
            stray_work_item,
            no_line_reason,
        }: OreWorkItem = ore_work_item;
        Self {
            stray_work_item: StrayWorkItemJson::from(stray_work_item),
            no_line_reason: NoLineReasonJson::from(no_line_reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeZone, Utc};
    use factory_domain::computed::line_of_work_item::no_line_reason::NoLineReason;
    use factory_domain::computed::place_of_work_item::stray_work_item::StrayWorkItem;

    use super::*;

    #[test]
    fn a_work_item_of_the_ore_is_served_as_a_stray_with_its_reason() {
        let updated_at: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 8, 9, 0, 0).unwrap();
        let ore_work_item: OreWorkItem = OreWorkItem {
            stray_work_item: StrayWorkItem {
                work_item_id: 1,
                iid: 1,
                project_path: "acme/product/roadmap".to_string(),
                title: "A work item on no line".to_string(),
                web_url: "https://gitlab.example.com/acme/product/roadmap/-/issues/1".to_string(),
                assignees: Vec::new(),
                feature_ids: Vec::new(),
                client_key: None,
                labels: Vec::new(),
                updated_at,
            },
            no_line_reason: NoLineReason::NoMainLabel,
        };
        let served_ore_work_item: serde_json::Value =
            serde_json::to_value(OreWorkItemJson::from(ore_work_item)).unwrap();
        assert_eq!(served_ore_work_item["project_path"], "acme/product/roadmap");
        assert_eq!(
            served_ore_work_item["no_line_reason"],
            serde_json::json!({ "kind": "no_main_label" })
        );
    }
}
