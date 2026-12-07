//! Integration-style tests using axum-test.

use std::collections::HashMap;

use axum::{middleware, routing::get, Router};
use axum_test::TestServer;
use http::header::{HeaderName, HeaderValue};
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};

use dataopsamler_backend::auth::create_access_token;
use dataopsamler_backend::config::Config;
use dataopsamler_backend::metrics::{setup_metrics, track_metrics};
use dataopsamler_backend::routes::api_router;
use dataopsamler_backend::state::AppState;

/// Build a test app identical to production.
fn test_app() -> TestServer {
    let config = Config {
        app_name: "test".into(),
        secret_key: "test-secret".into(),
        api_key: "test-api-key".into(),
        access_token_expire_minutes: 60,
        algorithm: "HS256".into(),
        bind_addr: "127.0.0.1:0".into(),
        cors_origins: vec!["*".into()],
        database_url: "postgresql://localhost/test".into(),
    };

    let metrics_handle = setup_metrics();
    let state = AppState::new(config);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .merge(api_router())
        .route(
            "/metrics",
            get(move || {
                let h = metrics_handle.clone();
                async move { h.render() }
            }),
        )
        .layer(middleware::from_fn(track_metrics))
        .layer(cors)
        .with_state(state);

    TestServer::new(app)
}

fn user_token() -> String {
    create_access_token("test-secret", "admin", 60, Some("user"))
}

fn auth_header(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {}", token)).unwrap(),
    )
}

fn api_key_header() -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("x-api-key"),
        HeaderValue::from_static("test-api-key"),
    )
}

// ── Health ───────────────────────────────────────────────────

#[tokio::test]
async fn health_returns_200() {
    let server = test_app();
    let res = server.get("/api/v1/health").await;
    res.assert_status_ok();
    res.assert_json(&json!({ "status": "healthy" }));
}

// ── Auth ─────────────────────────────────────────────────────

#[tokio::test]
async fn login_returns_server_error_when_database_unavailable() {
    let server = test_app();
    let mut form = HashMap::new();
    form.insert("username", "test-user");
    form.insert("password", "test-password-long-enough");
    let res = server.post("/api/v1/auth/login").form(&form).await;
    res.assert_status_internal_server_error();
}

#[tokio::test]
async fn login_rejects_invalid_password_without_database() {
    let server = test_app();
    for password in ["short".to_string(), "x".repeat(73), "a".repeat(16) + "\0"] {
        let mut form = HashMap::new();
        form.insert("username", "test-user");
        form.insert("password", password.as_str());
        server
            .post("/api/v1/auth/login")
            .form(&form)
            .await
            .assert_status_unauthorized();
    }
}

// ── Device data (API key) ────────────────────────────────────

fn sample_reading() -> serde_json::Value {
    json!({
        "device_id": "device-001",
        "timestamp": "2024-01-15T12:00:00Z",
        "total_energy": 1234.5,
        "power": 500.0,
        "apparent_power": 520.0,
        "reactive_power": 100.0,
        "voltage_ln": 230.0,
        "voltage_ll": 400.0,
        "power_factor": 0.96,
        "frequency": 50.0,
        "phase_sequence": 1,
        "voltage_l1_l2": 400.0,
        "voltage_l2_l3": 401.0,
        "voltage_l3_l1": 399.0,
        "phase_l1_voltage": 230.0,
        "phase_l1_current": 2.17
    })
}

#[tokio::test]
async fn submit_data_with_api_key() {
    let server = test_app();
    let (name, value) = api_key_header();
    let res = server
        .post("/api/v1/device/data")
        .add_header(name, value)
        .json(&sample_reading())
        .await;
    res.assert_status_ok();
    let body: serde_json::Value = res.json();
    assert_eq!(body["device_id"], "device-001");
    assert!(body["received_at"].is_string());
}

#[tokio::test]
async fn submit_data_bad_api_key() {
    let server = test_app();
    let res = server
        .post("/api/v1/device/data")
        .add_header(
            HeaderName::from_static("x-api-key"),
            HeaderValue::from_static("wrong-key"),
        )
        .json(&sample_reading())
        .await;
    res.assert_status(http::StatusCode::FORBIDDEN);
}

// ── GET /data (JWT auth) ─────────────────────────────────────

#[tokio::test]
async fn get_data_requires_jwt() {
    let server = test_app();
    let res = server.get("/api/v1/device/data").await;
    res.assert_status_unauthorized();
}

#[tokio::test]
async fn get_data_with_jwt() {
    let server = test_app();
    let token = user_token();

    // Submit one reading first.
    let (name, value) = api_key_header();
    server
        .post("/api/v1/device/data")
        .add_header(name, value)
        .json(&sample_reading())
        .await;

    let (name, value) = auth_header(&token);
    let res = server
        .get("/api/v1/device/data")
        .add_header(name, value)
        .await;
    res.assert_status_ok();
    let body: Vec<serde_json::Value> = res.json();
    assert!(!body.is_empty());
}

#[tokio::test]
async fn device_token_cannot_access_user_endpoints() {
    let server = test_app();
    for scope in [Some("device"), None] {
        let token = create_access_token("test-secret", "device-test", 60, scope);
        let (name, value) = auth_header(&token);
        server
            .get("/api/v1/device/data")
            .add_header(name, value)
            .await
            .assert_status(http::StatusCode::FORBIDDEN);
        let (name, value) = auth_header(&token);
        server
            .post("/api/v1/devices/code")
            .add_header(name, value)
            .await
            .assert_status(http::StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn user_token_cannot_submit_device_reading() {
    let server = test_app();
    let token = user_token();
    let mut reading = sample_reading();
    reading["device_id"] = json!("admin");
    let (name, value) = auth_header(&token);
    server
        .post("/api/v1/device/data/v2")
        .add_header(name, value)
        .json(&reading)
        .await
        .assert_status(http::StatusCode::FORBIDDEN);
}

// ── Registration flow ────────────────────────────────────────

#[tokio::test]
async fn full_registration_flow() {
    let server = test_app();
    let token = user_token();

    // 1. Generate a registration code.
    let (name, value) = auth_header(&token);
    let res = server
        .post("/api/v1/devices/code")
        .add_header(name, value)
        .await;
    res.assert_status_ok();
    let code_body: serde_json::Value = res.json();
    let code = code_body["registration_code"].as_str().unwrap();

    // 2. Register a device with the code.
    let res = server
        .post("/api/v1/devices/register")
        .json(&json!({
            "registration_code": code,
            "device_name": "Test Device",
            "device_description": "A test device"
        }))
        .await;
    res.assert_status_ok();
    let reg_body: serde_json::Value = res.json();
    let device_id = reg_body["device_id"].as_str().unwrap();
    let device_secret = reg_body["device_secret"].as_str().unwrap();

    // 3. Authenticate as the device.
    let res = server
        .post("/api/v1/auth/device")
        .json(&json!({
            "device_id": device_id,
            "device_secret": device_secret
        }))
        .await;
    res.assert_status_ok();
    let auth_body: serde_json::Value = res.json();
    let device_token = auth_body["access_token"].as_str().unwrap();

    // 4. Submit data via v2 (device JWT).
    let mut reading = sample_reading();
    reading["device_id"] = serde_json::Value::String(device_id.to_string());

    let (name, value) = auth_header(device_token);
    let res = server
        .post("/api/v1/device/data/v2")
        .add_header(name, value)
        .json(&reading)
        .await;
    res.assert_status_ok();
}

// ── Metrics ──────────────────────────────────────────────────

#[tokio::test]
async fn metrics_endpoint_returns_text() {
    let server = test_app();
    let res = server.get("/metrics").await;
    res.assert_status_ok();
}
