use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use factory_application::configuration_in_force::CheckedConfiguration;
use factory_application::use_cases::queries::floor_configuration::floor_configuration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_floor_configuration_document::json_document::written_in_document;
use factory_floor_configuration_document::written_floor_configuration::WrittenFloorConfiguration;
use serde::Serialize;
use ts_rs::TS;

use crate::http::app_state::AppState;
use crate::http::body::placed_fault_json::PlacedFaultJson;

/// The configuration in force as it was written, for editing, with its faults.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct WrittenConfigurationInForce {
    #[ts(type = "string")]
    pub saved_at: DateTime<Utc>,
    /// `null` when what is stored no longer has the shape of a configuration; the export still gives it.
    pub written_floor_configuration: Option<WrittenFloorConfiguration>,
    /// Empty unless the checks changed since the configuration was saved; there is no floor while it has any.
    pub placed_faults: Vec<PlacedFaultJson>,
}

/// GET /api/floor-configuration/written: the configuration in force as written, answered even when it has faults.
pub async fn written_floor_configuration(
    State(app_state): State<AppState>,
) -> Json<WrittenConfigurationInForce> {
    let checked_configuration: Arc<CheckedConfiguration> =
        floor_configuration(&app_state.configuration_in_force);
    // Read from the document, not made from the configuration: with an unknown word the document gives no configuration, and
    // it must still reach the page, where it is repaired.
    let written_floor_configuration: Option<WrittenFloorConfiguration> =
        written_in_document(&checked_configuration.saved_floor_configuration.document).ok();
    Json(WrittenConfigurationInForce {
        saved_at: checked_configuration.saved_floor_configuration.saved_at,
        written_floor_configuration,
        placed_faults: checked_configuration
            .placed_faults()
            .iter()
            .map(|placed_fault: &PlacedFault| PlacedFaultJson::from(placed_fault.clone()))
            .collect(),
    })
}
