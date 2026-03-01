//! # API Client Module
//!
//! HTTP client for communicating with the backend API server.
//! The device sends meter readings to the backend instead of writing to a database directly.
//! Uses HTTPS and API key authentication.

use crate::config::AppConfig;
use crate::protocol::models::ElectricityReading;
use serde::Serialize;
use tracing::{info, warn};

/// Payload sent to the backend API.
#[derive(Debug, Serialize)]
pub struct DeviceDataPayload {
    pub device_id: String,
    pub timestamp: String,
    pub total_energy: f64,
    pub power: f64,
    pub apparent_power: f64,
    pub reactive_power: f64,
    pub voltage_ln: f64,
    pub voltage_ll: f64,
    pub power_factor: f64,
    pub frequency: f64,
    pub phase_sequence: i32,
    pub voltage_l1_l2: f64,
    pub voltage_l2_l3: f64,
    pub voltage_l3_l1: f64,
    pub phase_l1_voltage: f64,
    pub phase_l1_current: f64,
    pub et_current_neutral: Option<f64>,
    pub et_run_hours: Option<f64>,
}

impl DeviceDataPayload {
    pub fn from_reading(reading: &ElectricityReading, device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            timestamp: reading.timestamp.to_rfc3339(),
            total_energy: reading.total_energy,
            power: reading.system.power,
            apparent_power: reading.system.apparent_power,
            reactive_power: reading.system.reactive_power,
            voltage_ln: reading.system.voltage_ln,
            voltage_ll: reading.system.voltage_ll,
            power_factor: reading.system.power_factor,
            frequency: reading.system.frequency,
            phase_sequence: reading.system.phase_sequence,
            voltage_l1_l2: reading.line_voltages.l1_l2,
            voltage_l2_l3: reading.line_voltages.l2_l3,
            voltage_l3_l1: reading.line_voltages.l3_l1,
            phase_l1_voltage: reading.phase_l1.voltage,
            phase_l1_current: reading.phase_l1.current,
            et_current_neutral: reading.et_series.as_ref().map(|et| et.current_neutral),
            et_run_hours: reading.et_series.as_ref().map(|et| et.run_hours),
        }
    }
}

/// API client for sending data to the backend.
pub struct ApiClient {
    client: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
    device_id: String,
}

impl ApiClient {
    /// Create a new API client from application config.
    pub fn new(config: &AppConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: config.api_base_url.clone(),
            api_key: config.api_key.clone(),
            device_id: config.device_id.clone(),
        }
    }

    /// Send a meter reading to the backend API.
    /// Returns Ok(()) on success, logs warnings on failure but does not crash.
    pub async fn send_reading(&self, reading: &ElectricityReading) -> Result<(), String> {
        let payload = DeviceDataPayload::from_reading(reading, &self.device_id);
        let url = format!("{}/device/data", self.base_url);

        let mut request = self.client.post(&url).json(&payload);

        if let Some(ref key) = self.api_key {
            request = request.header("X-API-Key", key);
        }

        match request.send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    info!("Successfully sent reading to backend");
                    Ok(())
                } else {
                    let status = resp.status();
                    let body = resp.text().await.unwrap_or_default();
                    warn!("Backend returned {}: {}", status, body);
                    Err(format!("Backend error: {}", status))
                }
            }
            Err(e) => {
                warn!("Failed to send reading to backend: {}", e);
                Err(format!("Request error: {}", e))
            }
        }
    }
}
