//! Shared application state (in-memory stores, config, metrics).

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::config::Config;
use crate::models::DeviceDataOut;

/// Metadata for a pending registration code.
#[derive(Debug, Clone)]
pub struct RegistrationCode {
    pub code: String,
    pub owner: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub used: bool,
}

/// Metadata for a registered device.
#[derive(Debug, Clone)]
pub struct RegisteredDevice {
    pub device_id: String,
    pub device_secret: String,
    pub device_name: String,
    pub device_description: String,
    pub owner: String,
}

/// Central application state shared across all handlers via `axum::extract::State`.
#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    /// Stored meter readings.
    pub readings: Arc<RwLock<Vec<DeviceDataOut>>>,
    /// Registration code → metadata.
    pub registration_codes: Arc<RwLock<HashMap<String, RegistrationCode>>>,
    /// device_id → registered device metadata.
    pub registered_devices: Arc<RwLock<HashMap<String, RegisteredDevice>>>,
    /// Static demo users (username → password hash/plain).
    pub demo_users: HashMap<String, String>,
}

impl AppState {
    /// Build a new `AppState` from a `Config`.
    pub fn new(config: Config) -> Self {
        let mut demo_users = HashMap::new();
        demo_users.insert("admin".to_string(), "admin".to_string());

        Self {
            config,
            readings: Arc::new(RwLock::new(Vec::new())),
            registration_codes: Arc::new(RwLock::new(HashMap::new())),
            registered_devices: Arc::new(RwLock::new(HashMap::new())),
            demo_users,
        }
    }
}
