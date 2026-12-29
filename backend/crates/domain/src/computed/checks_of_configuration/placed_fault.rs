use std::fmt;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;

/// A fault of a written configuration with the place it concerns, so that the page shows it beside the right field.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedFault {
    pub configuration_fault: ConfigurationFault,
    /// The keys and list positions (from 0) leading to the place from the top of the written configuration, for example
    /// `["lines", "development", "steps", 1, "place_count"]`. A fault between two things is at the one written later; a
    /// fault of no single field is at the thing itself, and one of the whole configuration at the empty list.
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
