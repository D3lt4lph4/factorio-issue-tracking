use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use factory_application::configuration_in_force::CheckedConfiguration;
use factory_application::use_cases::queries::floor_configuration::floor_configuration;
use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use serde::Serialize;
use ts_rs::TS;

use crate::http::app_state::AppState;

/// The configuration in force as it was written, for editing, with its faults.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct WrittenConfigurationInForce {
    #[ts(type = "string")]
    pub saved_at: DateTime<Utc>,
    /// `null` when what is stored no longer has the shape of a configuration; the export still gives it.
    pub written_floor_configuration: Option<WrittenFloorConfiguration>,
    /// Empty unless the checks changed since the configuration was saved; there is no floor while it has any.
    pub placed_faults: Vec<PlacedFault>,
}

/// GET /api/floor-configuration/written: the configuration in force as written, answered even when it has faults.
pub async fn written_floor_configuration(
    State(app_state): State<AppState>,
) -> Json<WrittenConfigurationInForce> {
    let checked_configuration: Arc<CheckedConfiguration> =
        floor_configuration(&app_state.configuration_in_force);
    Json(WrittenConfigurationInForce {
        saved_at: checked_configuration.saved_floor_configuration.saved_at,
        written_floor_configuration: checked_configuration.written_floor_configuration().cloned(),
        placed_faults: checked_configuration.placed_faults().to_vec(),
    })
}
