use serde::Serialize;
use ts_rs::TS;

/// What carries away the finished work items at the end of a line: the rocket of its own silo, or the train that
/// stops at its platform.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Shipping {
    #[default]
    Rocket,
    Train,
}
