use factory_domain::computed::stations::work_item_place::WorkItemPlace;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "WorkItemPlace")]
pub enum WorkItemPlaceJson {
    InWork,
    Waiting,
}

impl From<WorkItemPlace> for WorkItemPlaceJson {
    fn from(work_item_place: WorkItemPlace) -> Self {
        match work_item_place {
            WorkItemPlace::InWork => Self::InWork,
            WorkItemPlace::Waiting => Self::Waiting,
        }
    }
}
