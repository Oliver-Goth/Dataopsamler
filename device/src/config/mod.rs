//! # Configuration Module
//!
//! Loads device configuration from environment variables.
//!
//! Config loading order (later sources override earlier ones):
//!   1. `/etc/iot-device/config.env` — system-wide config written by the installer (mode 600)
//!   2. `.env` file in the working directory — local developer overrides
//!   3. Environment variables — runtime / systemd overrides
//!
//! All secrets and connection parameters are externalized — no hardcoded values.

use std::env;
use std::path::Path;

/// System-wide configuration path written by the installer.
pub const SYSTEM_CONFIG_PATH: &str = "/etc/iot-device/config.env";

/// Load the system-wide config file if it exists.
/// This should be called before `dotenvy::dotenv()` so that
/// the local `.env` can override system defaults.
pub fn load_system_config() {
    let path = Path::new(SYSTEM_CONFIG_PATH);
    if path.exists() {
        // dotenvy::from_path does NOT override already-set env vars,
        // so we call it first (system defaults), then .env (dev overrides),
        // and real env vars always win.
        if let Err(e) = dotenvy::from_path(path) {
            eprintln!("[WARN] Failed to load {}: {}", SYSTEM_CONFIG_PATH, e);
        }
    }
}

/// Device and connection configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Serial port name (e.g., "/dev/ttyUSB0", "COM3")
    pub serial_port: Option<String>,

    /// Baud rate for serial communication (default: 9600)
    #[allow(dead_code)]
    pub serial_baud_rate: u32,

    /// MODBUS slave ID override (None = auto-detect)
    pub modbus_slave_id: Option<u8>,

    /// Reading interval in seconds
    pub reading_interval: u64,

    /// Whether to run in test/simulation mode
    pub test_mode: bool,

    /// Backend API base URL
    pub api_base_url: String,

    /// API key for device authentication
    pub api_key: Option<String>,

    /// Unique device identifier
    pub device_id: String,
}

impl AppConfig {
    /// Load configuration from environment variables.
    ///
    /// Call `load_system_config()` then `dotenvy::dotenv().ok()` before this
    /// to respect the config loading order.
    pub fn from_env() -> Self {
        Self {
            serial_port: env::var("SERIAL_PORT").ok().filter(|s| !s.is_empty()),
            serial_baud_rate: env::var("SERIAL_BAUD_RATE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(9600),
            modbus_slave_id: env::var("MODBUS_SLAVE_ID")
                .ok()
                .and_then(|v| u8::from_str_radix(v.trim_start_matches("0x"), 16).ok()),
            reading_interval: env::var("READING_INTERVAL")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5),
            test_mode: env::var("TEST_MODE").is_ok(),
            api_base_url: env::var("API_BASE_URL")
                .unwrap_or_else(|_| "https://localhost:8000/api".to_string()),
            api_key: env::var("API_KEY").ok().filter(|s| !s.is_empty()),
            device_id: env::var("DEVICE_ID").unwrap_or_else(|_| "device-001".to_string()),
        }
    }
}
