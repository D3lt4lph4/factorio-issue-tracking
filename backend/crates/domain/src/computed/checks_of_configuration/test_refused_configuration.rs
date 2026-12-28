//! Reads the fault of a refused configuration in the unit tests.

use std::fmt::Debug;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::Validated;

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
