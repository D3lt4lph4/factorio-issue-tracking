//! Reads the fault of a refused configuration in the unit tests.

use std::fmt::Debug;

use crate::config_error::ConfigError;
use crate::configuration_fault::ConfigurationFault;
use crate::placed_fault::PlacedFault;
use crate::validated::Validated;

pub trait RefusedConfiguration {
    /// The one fault with its place; panics when there is none or several.
    fn only_placed_fault(self) -> PlacedFault;

    /// The fault reported before the others, when there may be several.
    fn first_fault(self) -> ConfigurationFault;

    fn only_fault(self) -> ConfigurationFault
    where
        Self: Sized,
    {
        self.only_placed_fault().configuration_fault
    }
}

impl<T: Debug> RefusedConfiguration for Validated<T> {
    fn first_fault(self) -> ConfigurationFault {
        self.unwrap_err()[0].configuration_fault.clone()
    }

    fn only_placed_fault(self) -> PlacedFault {
        let placed_faults: Vec<PlacedFault> = self.unwrap_err();
        let [placed_fault]: &[PlacedFault] = placed_faults.as_slice() else {
            panic!("one fault is expected, not {placed_faults:?}");
        };
        placed_fault.clone()
    }
}

impl<T: Debug> RefusedConfiguration for Result<T, ConfigError> {
    fn first_fault(self) -> ConfigurationFault {
        placed_faults(self).first_fault()
    }

    fn only_placed_fault(self) -> PlacedFault {
        placed_faults(self).only_placed_fault()
    }
}

fn placed_faults<T: Debug>(floor_configuration: Result<T, ConfigError>) -> Validated<T> {
    match floor_configuration {
        Err(ConfigError::Faulty(placed_faults)) => Err(placed_faults),
        other => panic!("a faulty configuration is expected, not {other:?}"),
    }
}
