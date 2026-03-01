//! # Data Models
//!
//! Data structures for electricity meter readings.
//! All measurements stored in human-readable units after conversion.

use serde::Serialize;

/// System-level measurements from the meter
#[derive(Debug, Clone, Serialize)]
pub struct SystemVariables {
    pub voltage_ln: f64,
    pub voltage_ll: f64,
    pub power: f64,
    pub apparent_power: f64,
    pub reactive_power: f64,
    pub power_factor: f64,
    pub frequency: f64,
    pub phase_sequence: i32,
}

/// Line-to-line voltages for 3-phase system
#[derive(Debug, Clone, Serialize)]
pub struct LineVoltages {
    pub l1_l2: f64,
    pub l2_l3: f64,
    pub l3_l1: f64,
}

/// Phase L1 measurements
#[derive(Debug, Clone, Serialize)]
pub struct PhaseL1 {
    pub voltage: f64,
    pub current: f64,
}

/// Optional measurements (ET series only)
#[derive(Debug, Clone, Serialize)]
pub struct ETSeries {
    pub current_neutral: f64,
    pub run_hours: f64,
}

/// Complete electricity meter reading
#[derive(Debug, Clone, Serialize)]
pub struct ElectricityReading {
    #[allow(dead_code)]
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub total_energy: f64,
    pub system: SystemVariables,
    pub line_voltages: LineVoltages,
    pub phase_l1: PhaseL1,
    pub et_series: Option<ETSeries>,
}
