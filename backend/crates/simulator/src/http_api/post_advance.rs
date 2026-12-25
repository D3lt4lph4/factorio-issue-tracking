use axum::Json;
use axum::extract::State;

use crate::http_api::simulator_state::SimulatorState;
use crate::http_api::world_summary::WorldSummary;

/// `POST /simulator/advance`: advances the world once and answers the summary.
pub async fn post_advance(State(simulator_state): State<SimulatorState>) -> Json<WorldSummary> {
    Json(simulator_state.advance_to_current_time())
}
