use axum::Json;
use axum::extract::State;
use factory_domain::factory::Factory;

use crate::app_state::AppState;

/// GET /api/factory: the validated configuration.
pub async fn factory(State(app_state): State<AppState>) -> Json<Factory> {
    Json(app_state.factory.as_ref().clone())
}
