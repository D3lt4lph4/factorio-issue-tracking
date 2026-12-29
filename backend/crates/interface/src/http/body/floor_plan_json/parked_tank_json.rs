use factory_domain::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use serde::Serialize;
use ts_rs::TS;

/// A tank beside a line for its work items set aside: kept open, to be handled later. An open work item the line
/// holds is in it when it carries this label, whatever step or storage label it also carries; an item carrying the
/// labels of two tanks of the line is in the first.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "ParkedTank")]
pub struct ParkedTankJson {
    pub name: String,
    pub label: String,
}

impl From<ParkedTankPlan> for ParkedTankJson {
    fn from(parked_tank_plan: ParkedTankPlan) -> Self {
        let ParkedTankPlan { name, label }: ParkedTankPlan = parked_tank_plan;
        Self {
            name,
            label: label.to_string(),
        }
    }
}
