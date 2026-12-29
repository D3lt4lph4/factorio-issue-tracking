pub mod configuration_place_json;

use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::placed_fault_json::configuration_place_json::ConfigurationPlaceJson;

/// A fault of a written configuration with the place it concerns, so that the page shows it beside the right field.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "PlacedFault")]
pub struct PlacedFaultJson {
    #[ts(type = "string")]
    pub message: String,
    /// The keys and list positions (from 0) leading to the place from the top of the written configuration, for example
    /// `["lines", "development", "steps", 1, "place_count"]`. A fault between two things is at the one written later; a
    /// fault of no single field is at the thing itself, and one of the whole configuration at the empty list.
    #[ts(type = "(string | number)[]")]
    pub place: ConfigurationPlaceJson,
}

impl From<PlacedFault> for PlacedFaultJson {
    fn from(placed_fault: PlacedFault) -> Self {
        let PlacedFault {
            configuration_fault,
            configuration_place,
        }: PlacedFault = placed_fault;
        Self {
            // A fault is served as its message.
            message: configuration_fault.to_string(),
            place: ConfigurationPlaceJson::from(configuration_place),
        }
    }
}

#[cfg(test)]
mod tests {
    use factory_domain::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
    use factory_domain::computed::checks_of_configuration::configuration_place::ConfigurationPlace;

    use super::*;

    #[test]
    fn a_fault_is_served_as_its_message_with_its_place() {
        let placed_fault: PlacedFault =
            ConfigurationFault::NoLines.at(ConfigurationPlace::section("lines"));
        assert_eq!(
            serde_json::to_value(PlacedFaultJson::from(placed_fault)).unwrap(),
            serde_json::json!({
                "message": "the configuration has no line; at least one line is required",
                "place": ["lines"],
            })
        );
    }
}
