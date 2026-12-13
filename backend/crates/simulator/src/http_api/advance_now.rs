use axum::Json;
use axum::extract::State;
use chrono::Utc;

use crate::http_api::simulator_state::SimulatorState;
use crate::rules::advance::advance;
use crate::rules::summarize_world::{WorldSummary, summarize_world};

/// Advances the world once, stamped with the real current time. Used by `POST /simulator/advance` and by the timer.
pub fn advance_world(state: &SimulatorState) -> WorldSummary {
    let mut world = state.world.lock().expect("the world lock is not poisoned");
    advance(&mut world, &state.setup, Utc::now());
    summarize_world(&world, &state.setup)
}

/// `POST /simulator/advance`: advances the world once and answers the summary.
pub async fn advance_now(State(state): State<SimulatorState>) -> Json<WorldSummary> {
    Json(advance_world(&state))
}
