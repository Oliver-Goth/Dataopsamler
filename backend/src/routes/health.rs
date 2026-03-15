//! Health-check route: GET /api/v1/health

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

use crate::state::AppState;

async fn health() -> Json<Value> {
    Json(json!({ "status": "healthy" }))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(health))
}
