use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use serde::Serialize;
use ts_rs::TS;

/// A legitimate way out of a line that is not its last step, for example closed without development.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "Exit")]
pub struct ExitJson {
    pub name: String,
    pub label: String,
}

impl From<ExitPlan> for ExitJson {
    fn from(exit_plan: ExitPlan) -> Self {
        let ExitPlan { name, label }: ExitPlan = exit_plan;
        Self {
            name,
            label: label.to_string(),
        }
    }
}
