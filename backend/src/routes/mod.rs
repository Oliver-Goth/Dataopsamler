//! Route module – assembles all sub-routers into one `Router`.

pub mod auth;
pub mod device;
pub mod devices;
pub mod health;

use axum::Router;

use crate::state::AppState;

/// Build the complete API router under `/api/v1`.
pub fn api_router() -> Router<AppState> {
    Router::new()
        .nest("/api/v1/auth", auth::router())
        .nest("/api/v1/device", device::router())
        .nest("/api/v1/devices", devices::router())
        .nest("/api/v1", health::router())
}
