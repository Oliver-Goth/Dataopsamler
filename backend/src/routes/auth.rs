//! Auth routes: `POST /token` (user login), `POST /device` (device login).

use axum::{extract::State, http::StatusCode, routing::post, Form, Json, Router};

use crate::auth::create_access_token;
use crate::models::{DeviceTokenRequest, LoginForm, TokenResponse};
use crate::state::AppState;

/// POST /api/v1/auth/token – OAuth2-style user login (form data).
async fn login(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Result<Json<TokenResponse>, StatusCode> {
    if !(16..=72).contains(&form.password.len()) || form.password.contains('\0') {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let valid =
        crate::db::authenticate_user(&state.config.database_url, &form.username, &form.password)
            .await
            .map_err(|error| {
                tracing::error!("user authentication database error: {error}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = create_access_token(
        &state.config.secret_key,
        &form.username,
        state.config.access_token_expire_minutes,
        Some("user"),
    );

    Ok(Json(TokenResponse {
        access_token: token,
        token_type: "bearer".into(),
    }))
}

/// POST /api/v1/auth/device – device authentication (JSON body).
async fn device_login(
    State(state): State<AppState>,
    Json(body): Json<DeviceTokenRequest>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let devices = state.registered_devices.read().await;
    let dev = devices
        .get(&body.device_id)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if dev.device_secret != body.device_secret {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = create_access_token(
        &state.config.secret_key,
        &body.device_id,
        state.config.access_token_expire_minutes,
        Some("device"),
    );

    Ok(Json(TokenResponse {
        access_token: token,
        token_type: "bearer".into(),
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        // README documents `/login`; `/token` kept as an OAuth2-style alias.
        .route("/login", post(login))
        .route("/token", post(login))
        .route("/device", post(device_login))
}
