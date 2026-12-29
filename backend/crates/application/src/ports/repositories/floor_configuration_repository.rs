use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// The floor configurations ever saved, of which the newest is in force.
pub trait FloorConfigurationRepository: Send + Sync {
    /// The configuration saved last; `None` when none was ever saved.
    fn newest(&self) -> BoxFuture<'_, Result<Option<SavedFloorConfiguration>, RepositoryError>>;

    /// Saves the configuration as the newest one; the earlier ones are kept.
    fn save<'a>(
        &'a self,
        floor_configuration: &'a FloorConfiguration,
    ) -> BoxFuture<'a, Result<SavedFloorConfiguration, RepositoryError>>;
}

/// A floor configuration as it was saved; whether it passes the checks is not known here.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedFloorConfiguration {
    /// Greater than those of the configurations saved before.
    pub id: i64,
    pub saved_at: DateTime<Utc>,
    /// The text that was saved, kept so that it can be exported even when it can no longer be read.
    pub document: String,
    /// What the document writes, not checked; or why it writes no configuration: its shape is not that of one, or it holds
    /// words that are not on their closed list.
    pub floor_configuration: Result<FloorConfiguration, Vec<PlacedFault>>,
}
