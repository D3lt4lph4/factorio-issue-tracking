use axum::Json;
use axum::extract::State;

use crate::http_api::simulator_state::SimulatorState;
use crate::rules::summarize_world::{WorldSummary, summarize_world};

/// `GET /simulator`: how many open items sit where, and how many times the world advanced.
pub async fn simulator_summary(State(state): State<SimulatorState>) -> Json<WorldSummary> {
    let world = state.world.lock().expect("the world lock is not poisoned");
    Json(summarize_world(&world, &state.setup))
}
