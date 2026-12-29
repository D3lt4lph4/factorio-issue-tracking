use crate::aggregates::floor_configuration::factory_flow::FactoryFlow;

/// One walled factory of the floor, as the owner writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Factory {
    pub name: String,
    /// The name of a zone, for example `B2`; whether there is such a zone is not known here.
    pub zone: String,
    /// The way its lines run; `None` when left out: to the right.
    pub flows: Option<FactoryFlow>,
}
