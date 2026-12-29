use factory_domain::computed::floor_plan::line_plan::LinePlan;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::floor_configuration_part_json::line_only_json::LineOnlyJson;
use crate::http::body::floor_configuration_part_json::shipping_json::ShippingJson;
use crate::http::body::floor_plan_json::exit_json::ExitJson;
use crate::http::body::floor_plan_json::line_destination_json::LineDestinationJson;
use crate::http::body::floor_plan_json::parked_tank_json::ParkedTankJson;
use crate::http::body::floor_plan_json::step_json::StepJson;
use crate::http::body::floor_plan_json::storage_json::StorageJson;

/// A process pipeline made of steps, for example functional requirements or development.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Line")]
pub struct LineJson {
    /// The key of the line in the configuration file, for example `development`.
    pub key: String,
    pub name: String,
    /// The name of the factory the line stands in, for example `From clients`.
    pub factory_name: String,
    pub steps: Vec<StepJson>,
    pub exits: Vec<ExitJson>,
    /// Where items wait before the first step until they are started; `None` when the line has none.
    pub storage: Option<StorageJson>,
    /// The label that puts a work item on this line, for example `cat::dev`. Lines may share one when their restrictions
    /// never take the same work item, with at most one line without a restriction.
    pub main_label: String,
    /// Which work items the line takes among those of its main label; `None` takes those no restricted line takes.
    pub only: Option<LineOnlyJson>,
    /// What carries away the finished work items of a line that ends.
    pub ships_by: ShippingJson,
    /// The name under which the line is drawn with its neighbours of the same group, for example `From clients`; `None` for none.
    pub group: Option<String>,
    /// The tanks for the work items of the line set aside, in the order of the file; empty when the line has none.
    pub parked_tanks: Vec<ParkedTankJson>,
    pub destination: LineDestinationJson,
}

impl From<LinePlan> for LineJson {
    fn from(line_plan: LinePlan) -> Self {
        let LinePlan {
            key,
            name,
            factory_name,
            steps,
            exits,
            storage,
            main_label,
            only,
            ships_by,
            group,
            parked_tanks,
            destination,
        }: LinePlan = line_plan;
        Self {
            key,
            name,
            factory_name,
            steps: steps.into_iter().map(StepJson::from).collect(),
            exits: exits.into_iter().map(ExitJson::from).collect(),
            storage: storage.map(StorageJson::from),
            main_label: main_label.to_string(),
            only: only.map(LineOnlyJson::from),
            ships_by: ShippingJson::from(ships_by),
            group,
            parked_tanks: parked_tanks.into_iter().map(ParkedTankJson::from).collect(),
            destination: LineDestinationJson::from(destination),
        }
    }
}
