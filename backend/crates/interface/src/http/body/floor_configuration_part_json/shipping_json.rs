use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use serde::Serialize;
use ts_rs::TS;

/// What carries away the finished work items at the end of a line: the rocket of its own silo, or the train that
/// stops at its platform.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "Shipping")]
pub enum ShippingJson {
    Rocket,
    Train,
}

impl From<Shipping> for ShippingJson {
    fn from(shipping: Shipping) -> Self {
        match shipping {
            Shipping::Rocket => Self::Rocket,
            Shipping::Train => Self::Train,
        }
    }
}
