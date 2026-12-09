//! Device data routes:
//!   POST /data    – submit reading (API-key auth)
//!   POST /data/v2 – submit reading (device JWT auth)
//!   GET  /data    – query readings (user JWT auth)

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;

use crate::auth::verify_token;
use crate::models::{DeviceDataIn, DeviceDataOut};
use crate::state::AppState;

/// Optional query parameters for GET /data.
#[derive(Debug, Deserialize)]
pub struct DataQuery {
    pub device_id: Option<String>,
    pub limit: Option<usize>,
}

// ── Helpers ──────────────────────────────────────────────────

/// Extract and validate the `X-API-Key` header.
fn extract_api_key<'a>(headers: &'a HeaderMap, expected: &str) -> Result<&'a str, StatusCode> {
    let key = headers
        .get("X-API-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::FORBIDDEN)?;
    if key != expected {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(key)
}

/// Extract a bearer token from the `Authorization` header.
fn extract_bearer(headers: &HeaderMap) -> Result<&str, StatusCode> {
    let auth = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    auth.strip_prefix("Bearer ").ok_or(StatusCode::UNAUTHORIZED)
}

// ── Handlers ─────────────────────────────────────────────────

/// POST /api/v1/device/data – submit a meter reading (API-key guard).
async fn submit_data(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DeviceDataIn>,
) -> Result<Json<DeviceDataOut>, StatusCode> {
    extract_api_key(&headers, &state.config.api_key)?;

    let received_at = chrono::Utc::now().to_rfc3339();
    let out = DeviceDataOut::from_input(body, received_at);

    metrics::counter!(
        "device_data_ingested_total",
        &[("device_id", out.device_id.clone())]
    )
    .increment(1);

    state.readings.write().await.push(out.clone());

    Ok(Json(out))
}

/// POST /api/v1/device/data/v2 – submit a meter reading (device JWT guard).
async fn submit_data_v2(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DeviceDataIn>,
) -> Result<Json<DeviceDataOut>, StatusCode> {
    let token = extract_bearer(&headers)?;
    let claims = verify_token(&state.config.secret_key, token).ok_or(StatusCode::UNAUTHORIZED)?;

    // Ensure the token subject matches the device_id in the payload.
    if claims.scope.as_deref() != Some("device") || claims.sub != body.device_id {
        return Err(StatusCode::FORBIDDEN);
    }

    let received_at = chrono::Utc::now().to_rfc3339();
    let out = DeviceDataOut::from_input(body, received_at);

    metrics::counter!(
        "device_data_ingested_total",
        &[("device_id", out.device_id.clone())]
    )
    .increment(1);

    state.readings.write().await.push(out.clone());

    Ok(Json(out))
}

/// GET /api/v1/device/data – query stored readings (user JWT guard).
async fn get_data(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<DataQuery>,
) -> Result<Json<Vec<DeviceDataOut>>, StatusCode> {
    let token = extract_bearer(&headers)?;
    let claims = verify_token(&state.config.secret_key, token).ok_or(StatusCode::UNAUTHORIZED)?;
    if claims.scope.as_deref() != Some("user") {
        return Err(StatusCode::FORBIDDEN);
    }

    let readings = state.readings.read().await;

    let filtered: Vec<DeviceDataOut> = readings
        .iter()
        .filter(|r| {
            params
                .device_id
                .as_ref()
                .is_none_or(|id| &r.device_id == id)
        })
        .cloned()
        .collect();

    let limit = params.limit.unwrap_or(100);
    let result: Vec<DeviceDataOut> = filtered.into_iter().rev().take(limit).collect();

    Ok(Json(result))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/data", get(get_data).post(submit_data))
        .route("/data/v2", post(submit_data_v2))
}
