use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use serde::Serialize;
use ts_rs::TS;

/// Which way the lines of a factory run. To the right, they are rows, one under the other: a factory of rows. Down or
/// up, they are columns, side by side: a factory of columns.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "FactoryFlow")]
pub enum FactoryFlowJson {
    Right,
    Down,
    Up,
}

impl From<FactoryFlow> for FactoryFlowJson {
    fn from(factory_flow: FactoryFlow) -> Self {
        match factory_flow {
            FactoryFlow::Right => Self::Right,
            FactoryFlow::Down => Self::Down,
            FactoryFlow::Up => Self::Up,
        }
    }
}
