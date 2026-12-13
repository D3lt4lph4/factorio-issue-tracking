use axum::Json;
use serde_json::{Value, json};

/// GET /api/health: answers as long as the server runs.
pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
