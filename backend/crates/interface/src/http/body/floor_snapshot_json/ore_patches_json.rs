use factory_domain::computed::ore_patches::OrePatch;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_snapshot_json::ore_work_item_json::OreWorkItemJson;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "OrePatch")]
pub struct OrePatchJson {
    /// The subgroup or project directly inside a read group (`mobile`, `roadmap`), or the full path of a project inside none.
    pub name: String,
    pub work_item_count: u32,
    /// The longest untouched first.
    pub ore_work_items: Vec<OreWorkItemJson>,
}

impl From<OrePatch> for OrePatchJson {
    fn from(ore_patch: OrePatch) -> Self {
        let OrePatch {
            name,
            work_item_count,
            ore_work_items,
        }: OrePatch = ore_patch;
        Self {
            name,
            work_item_count,
            ore_work_items: ore_work_items
                .into_iter()
                .map(OreWorkItemJson::from)
                .collect(),
        }
    }
}
