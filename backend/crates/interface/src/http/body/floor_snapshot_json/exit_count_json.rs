use factory_domain::computed::served_floor::exit_count::ExitCount;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "ExitCount")]
pub struct ExitCountJson {
    pub label: String,
    pub work_item_count: u32,
}

impl From<ExitCount> for ExitCountJson {
    fn from(exit_count: ExitCount) -> Self {
        let ExitCount {
            label,
            work_item_count,
        }: ExitCount = exit_count;
        Self {
            label: label.to_string(),
            work_item_count,
        }
    }
}
