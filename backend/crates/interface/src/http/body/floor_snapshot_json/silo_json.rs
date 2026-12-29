use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::computed::rockets_of_line::{Rocket, RocketWorkItem, Silo};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Silo")]
pub struct SiloJson {
    /// The rocket of the iteration whose dates contain today; `None` when no known iteration does.
    pub loading_rocket: Option<RocketJson>,
    /// What the loading rocket carries; empty without one.
    pub loading_rocket_work_items: Vec<RocketWorkItemJson>,
    /// The rockets of the iterations that ended, the most recent first.
    pub launched_rockets: Vec<RocketJson>,
    /// Every work item the line ever closed, in a rocket or not.
    pub closed_work_item_count: u32,
}

/// One iteration and how many work items were closed during its dates after a last step on the line.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Rocket")]
pub struct RocketJson {
    /// The iteration's title; empty when it has none.
    pub title: String,
    #[ts(type = "string")]
    pub start_date: NaiveDate,
    #[ts(type = "string")]
    pub due_date: NaiveDate,
    pub work_item_count: u32,
}

#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "RocketWorkItem")]
pub struct RocketWorkItemJson {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    #[ts(type = "string")]
    pub closed_at: DateTime<Utc>,
}

impl From<Silo> for SiloJson {
    fn from(silo: Silo) -> Self {
        let Silo {
            loading_rocket,
            loading_rocket_work_items,
            launched_rockets,
            closed_work_item_count,
        }: Silo = silo;
        Self {
            loading_rocket: loading_rocket.map(RocketJson::from),
            loading_rocket_work_items: loading_rocket_work_items
                .into_iter()
                .map(RocketWorkItemJson::from)
                .collect(),
            launched_rockets: launched_rockets.into_iter().map(RocketJson::from).collect(),
            closed_work_item_count,
        }
    }
}

impl From<Rocket> for RocketJson {
    fn from(rocket: Rocket) -> Self {
        let Rocket {
            title,
            start_date,
            due_date,
            work_item_count,
        }: Rocket = rocket;
        Self {
            title,
            start_date,
            due_date,
            work_item_count,
        }
    }
}

impl From<RocketWorkItem> for RocketWorkItemJson {
    fn from(rocket_work_item: RocketWorkItem) -> Self {
        let RocketWorkItem {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            closed_at,
        }: RocketWorkItem = rocket_work_item;
        Self {
            work_item_id,
            iid,
            project_path,
            title,
            web_url,
            assignees,
            closed_at,
        }
    }
}
