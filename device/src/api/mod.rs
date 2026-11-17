//! # API Client Module
//!
//! HTTP client for communicating with the backend API server.
//! The device sends meter readings to the backend instead of writing to a database directly.
//! Uses HTTPS and API key authentication.

use crate::config::AppConfig;
use crate::protocol::models::ElectricityReading;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::Mutex;
use tracing::{info, warn};

/// Maximum number of readings buffered while the backend is unreachable.
/// Once exceeded, the oldest entries are dropped to keep memory bounded.
const OFFLINE_BUFFER_CAPACITY: usize = 1024;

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
    /// Readings that failed to upload, waiting to be retried.
    /// Bounded ring-buffer (`OFFLINE_BUFFER_CAPACITY`).
    offline_buffer: Mutex<VecDeque<DeviceDataPayload>>,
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
            offline_buffer: Mutex::new(VecDeque::with_capacity(OFFLINE_BUFFER_CAPACITY)),
        }
    }

    /// Returns the number of readings currently buffered (visible to tests).
    #[allow(dead_code)]
    pub fn buffered_count(&self) -> usize {
        self.offline_buffer.lock().map(|b| b.len()).unwrap_or(0)
    }

    fn buffer_push(&self, payload: DeviceDataPayload) {
        if let Ok(mut buf) = self.offline_buffer.lock() {
            if buf.len() >= OFFLINE_BUFFER_CAPACITY {
                buf.pop_front();
                warn!(
                    "Offline buffer full ({}), dropped oldest reading",
                    OFFLINE_BUFFER_CAPACITY
                );
            }
            buf.push_back(payload);
        }
    }

    fn buffer_drain(&self) -> Vec<DeviceDataPayload> {
        match self.offline_buffer.lock() {
            Ok(mut buf) => buf.drain(..).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// POST one payload. Returns Err on transport failure or non-2xx status.
    async fn post_payload(&self, payload: &DeviceDataPayload) -> Result<(), String> {
        let url = format!("{}/device/data", self.base_url);
        let mut request = self.client.post(&url).json(payload);
        if let Some(ref key) = self.api_key {
            request = request.header("X-API-Key", key);
        }

        match request.send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    Ok(())
                } else {
                    let status = resp.status();
                    let body = resp.text().await.unwrap_or_default();
                    Err(format!("backend {}: {}", status, body))
                }
            }
            Err(e) => Err(format!("request error: {}", e)),
        }
    }

    /// Send a meter reading to the backend API.
    ///
    /// On failure the reading is appended to a bounded in-memory offline buffer
    /// and re-tried on the next successful send. This lets the device tolerate
    /// short network outages without losing samples.
    pub async fn send_reading(&self, reading: &ElectricityReading) -> Result<(), String> {
        let payload = DeviceDataPayload::from_reading(reading, &self.device_id);

        // First, try to flush any backlog. We send oldest-first, stopping at the
        // first failure so the buffer keeps its order.
        let backlog = self.buffer_drain();
        let mut requeued = false;
        for old in backlog {
            if requeued {
                self.buffer_push(old);
                continue;
            }
            if let Err(e) = self.post_payload(&old).await {
                warn!("Backend still unreachable while flushing backlog: {}", e);
                self.buffer_push(old);
                requeued = true;
            }
        }

        // Now try the fresh reading.
        match self.post_payload(&payload).await {
            Ok(()) => {
                info!("Successfully sent reading to backend");
                Ok(())
            }
            Err(e) => {
                warn!("Buffering reading for later retry: {}", e);
                self.buffer_push(payload);
                Err(e)
            }
        }
    }
}
