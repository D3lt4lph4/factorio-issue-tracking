use crate::world::World;
use axum::Json;
use axum::extract::State;
use std::sync::MutexGuard;

use crate::http_api::simulator_state::SimulatorState;
use crate::http_api::world_summary::WorldSummary;

/// `GET /simulator`: how many open issues sit where, and how many times the world advanced.
pub async fn simulator_summary(
    State(simulator_state): State<SimulatorState>,
) -> Json<WorldSummary> {
    let world: MutexGuard<'_, World> = simulator_state.locked_world();
    Json(WorldSummary::of(&world, &simulator_state.gitlab_layout))
}
