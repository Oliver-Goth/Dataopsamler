//! Pydantic-equivalent data models (serde structs) for the IoT platform.

use serde::{Deserialize, Serialize};

// ── Device data (meter readings) ─────────────────────────────

/// Payload received from a device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceDataIn {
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
    #[serde(default)]
    pub et_current_neutral: Option<f64>,
    #[serde(default)]
    pub et_run_hours: Option<f64>,
}

/// Response returned after storing a device reading.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceDataOut {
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
    #[serde(default)]
    pub et_current_neutral: Option<f64>,
    #[serde(default)]
    pub et_run_hours: Option<f64>,
    pub received_at: Option<String>,
}

impl DeviceDataOut {
    pub fn from_input(input: DeviceDataIn, received_at: String) -> Self {
        Self {
            device_id: input.device_id,
            timestamp: input.timestamp,
            total_energy: input.total_energy,
            power: input.power,
            apparent_power: input.apparent_power,
            reactive_power: input.reactive_power,
            voltage_ln: input.voltage_ln,
            voltage_ll: input.voltage_ll,
            power_factor: input.power_factor,
            frequency: input.frequency,
            phase_sequence: input.phase_sequence,
            voltage_l1_l2: input.voltage_l1_l2,
            voltage_l2_l3: input.voltage_l2_l3,
            voltage_l3_l1: input.voltage_l3_l1,
            phase_l1_voltage: input.phase_l1_voltage,
            phase_l1_current: input.phase_l1_current,
            et_current_neutral: input.et_current_neutral,
            et_run_hours: input.et_run_hours,
            received_at: Some(received_at),
        }
    }
}

// ── Auth ──────────────────────────────────────────────────────

/// JWT token response.
#[derive(Debug, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
}

/// Login form data (application/x-www-form-urlencoded).
#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
    #[allow(dead_code)]
    pub grant_type: Option<String>,
}

// ── Device registration ──────────────────────────────────────

/// Returned when the dashboard user requests a registration code.
#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateCodeResponse {
    pub registration_code: String,
    pub expires_in_seconds: u64,
}

/// Sent by the installer to register a new device.
#[derive(Debug, Deserialize)]
pub struct DeviceRegisterRequest {
    pub registration_code: String,
    pub device_name: String,
    #[serde(default)]
    pub device_description: String,
}

/// Returned after successful device registration.
#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceRegisterResponse {
    pub device_id: String,
    pub device_secret: String,
}

/// Sent by the device runtime to authenticate.
#[derive(Debug, Deserialize)]
pub struct DeviceTokenRequest {
    pub device_id: String,
    pub device_secret: String,
}
