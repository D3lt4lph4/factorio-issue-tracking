use axum::Json;
use axum::extract::State;

use crate::http_api::simulator_requests::world_summary::WorldSummary;
use crate::http_api::simulator_state::SimulatorState;

/// `POST /simulator/advance`: advances the world once and answers the summary.
pub async fn post_advance(State(simulator_state): State<SimulatorState>) -> Json<WorldSummary> {
    Json(simulator_state.advance_to_current_time())
}
