//! # Configuration Module
//!
//! Loads device configuration from environment variables (with `.env` file support).
//! All secrets and connection parameters are externalized — no hardcoded values.

use std::env;

/// Device and connection configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Serial port name (e.g., "/dev/ttyUSB0", "COM3")
    pub serial_port: Option<String>,

    /// Baud rate for serial communication (default: 9600)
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
    /// Call `dotenvy::dotenv().ok()` before this to load `.env` file.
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
