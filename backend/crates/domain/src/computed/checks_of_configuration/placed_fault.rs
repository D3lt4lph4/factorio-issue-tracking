use std::fmt;

use serde::{Serialize, Serializer};
use ts_rs::TS;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;

/// A fault of a written configuration with the place it concerns, so that the page shows it beside the right field.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PlacedFault {
    #[serde(rename = "message")]
    #[ts(type = "string")]
    pub configuration_fault: ConfigurationFault,
    /// The keys and list positions (from 0) leading to the place from the top of the written configuration, for example
    /// `["lines", "development", "steps", 1, "place_count"]`. A fault between two things is at the one written later; a
    /// fault of no single field is at the thing itself, and one of the whole configuration at the empty list.
    #[serde(rename = "place")]
    #[ts(type = "(string | number)[]")]
    pub configuration_place: ConfigurationPlace,
}

impl ConfigurationFault {
    pub fn at(self, configuration_place: ConfigurationPlace) -> PlacedFault {
        PlacedFault {
            configuration_fault: self,
            configuration_place,
        }
    }
}

/// A fault is served as its message.
impl Serialize for ConfigurationFault {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// As in the log: the place, then the message.
impl fmt::Display for PlacedFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}: {}",
            self.configuration_place, self.configuration_fault
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_is_served_as_its_message_with_its_place() {
        let placed_fault: PlacedFault =
            ConfigurationFault::NoLines.at(ConfigurationPlace::section("lines"));
        assert_eq!(
            serde_json::to_value(&placed_fault).unwrap(),
            serde_json::json!({
                "message": "the configuration has no line; at least one line is required",
                "place": ["lines"],
            })
        );
    }
}
