//! Reads the fault of a configuration text refused in the unit tests.

use std::fmt::Debug;

use factory_domain::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use factory_domain::computed::checks_of_configuration::faults_of_floor_configuration::FaultsOfFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;

use crate::document_error::DocumentError;

pub trait RefusedConfiguration {
    /// The one fault; panics when there is none or several.
    fn only_fault(self) -> ConfigurationFault;

    /// The fault reported before the others, when there may be several.
    fn first_fault(self) -> ConfigurationFault;
}

impl<T: Debug> RefusedConfiguration for Result<T, DocumentError> {
    fn only_fault(self) -> ConfigurationFault {
        let placed_faults: Vec<PlacedFault> = placed_faults(self);
        let [placed_fault]: &[PlacedFault] = placed_faults.as_slice() else {
            panic!("one fault is expected, not {placed_faults:?}");
        };
        placed_fault.configuration_fault.clone()
    }

    fn first_fault(self) -> ConfigurationFault {
        placed_faults(self)[0].configuration_fault.clone()
    }
}

fn placed_faults<T: Debug>(floor_configuration: Result<T, DocumentError>) -> Vec<PlacedFault> {
    match floor_configuration {
        Err(DocumentError::Faulty(FaultsOfFloorConfiguration(placed_faults))) => placed_faults,
        other => panic!("a faulty configuration is expected, not {other:?}"),
    }
}
