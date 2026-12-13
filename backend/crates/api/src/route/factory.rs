use axum::Json;
use axum::extract::State;
use factory_domain::factory::Factory;

use crate::app_state::AppState;

/// GET /api/factory: the validated configuration.
pub async fn factory(State(state): State<AppState>) -> Json<Factory> {
    Json(state.factory.as_ref().clone())
}
