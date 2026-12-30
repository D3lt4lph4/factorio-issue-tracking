use serde::Serialize;
use ts_rs::TS;

use crate::http::body::placed_fault_json::PlacedFaultJson;

/// Why a configuration was not saved: its faults, each with its place.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ConfigurationRefusal {
    pub error_message: String,
    /// At least one.
    pub placed_faults: Vec<PlacedFaultJson>,
}
