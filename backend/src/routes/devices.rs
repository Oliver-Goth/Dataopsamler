//! Device management routes:
//!   POST /code     – generate a registration code (user JWT auth)
//!   POST /register – register a device with a code  (public)

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use rand::Rng;
use uuid::Uuid;

use crate::auth::verify_token;
use crate::models::{DeviceRegisterRequest, DeviceRegisterResponse, GenerateCodeResponse};
use crate::state::{AppState, RegisteredDevice, RegistrationCode};

/// Extract a bearer token from the `Authorization` header.
fn extract_bearer(headers: &HeaderMap) -> Result<&str, StatusCode> {
    let auth = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    auth.strip_prefix("Bearer ").ok_or(StatusCode::UNAUTHORIZED)
}

/// Generate a random 8-digit numeric registration code.
fn generate_code() -> String {
    let mut rng = rand::thread_rng();
    let n: u32 = rng.gen_range(10_000_000..100_000_000);
    n.to_string()
}

// ── Handlers ─────────────────────────────────────────────────

/// POST /api/v1/devices/code – create a time-limited registration code.
async fn create_code(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<GenerateCodeResponse>, StatusCode> {
    let token = extract_bearer(&headers)?;
    let claims = verify_token(&state.config.secret_key, token).ok_or(StatusCode::UNAUTHORIZED)?;
    if claims.scope.as_deref() != Some("user") {
        return Err(StatusCode::FORBIDDEN);
    }

    let code = generate_code();
    let expires_in: u64 = 300; // 5 minutes

    let reg = RegistrationCode {
        code: code.clone(),
        owner: claims.sub,
        expires_at: chrono::Utc::now() + chrono::Duration::seconds(expires_in as i64),
        used: false,
    };

    state
        .registration_codes
        .write()
        .await
        .insert(code.clone(), reg);

    Ok(Json(GenerateCodeResponse {
        registration_code: code,
        expires_in_seconds: expires_in,
    }))
}

/// POST /api/v1/devices/register – exchange a registration code for device credentials.
async fn register_device(
    State(state): State<AppState>,
    Json(body): Json<DeviceRegisterRequest>,
) -> Result<Json<DeviceRegisterResponse>, StatusCode> {
    let mut codes = state.registration_codes.write().await;

    let reg = codes
        .get_mut(&body.registration_code)
        .ok_or(StatusCode::BAD_REQUEST)?;

    if reg.used {
        return Err(StatusCode::BAD_REQUEST);
    }
    if chrono::Utc::now() > reg.expires_at {
        return Err(StatusCode::BAD_REQUEST);
    }

    reg.used = true;

    let device_id = Uuid::new_v4().to_string();
    let device_secret = Uuid::new_v4().to_string();

    let registered = RegisteredDevice {
        device_id: device_id.clone(),
        device_secret: device_secret.clone(),
        device_name: body.device_name,
        device_description: body.device_description,
        owner: reg.owner.clone(),
    };

    state
        .registered_devices
        .write()
        .await
        .insert(device_id.clone(), registered);

    Ok(Json(DeviceRegisterResponse {
        device_id,
        device_secret,
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/code", post(create_code))
        .route("/register", post(register_device))
}
