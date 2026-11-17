//! # Meter Reading Logic
//!
//! High-level functions for reading and processing data from Carlo Gavazzi EM340
//! electricity meters. This module handles:
//!
//! - Slave ID auto-detection
//! - Reading all meter registers (energy, power, voltage, current, etc.)
//! - Data conversion from raw values to human-readable units
//! - Formatted display of readings by category
//! - Continuous reading loop with configurable interval
//! - Sending readings to the backend API
//!
//! ## Register Map (Carlo Gavazzi EM340 Physical Addresses)
//! - 0x0034: Total Energy (kWh*10)
//! - 0x0102-0x0110: System measurements (voltage, power, PF, frequency, phase sequence)
//! - 0x011E, 0x012C, 0x013A: Line-to-line voltages (L1-L2, L2-L3, L3-L1)
//! - 0x0000, 0x000C: Phase L1 measurements (voltage, current)
//! - 0x00F8, 0x00FE: Optional ET series measurements (neutral current, run hours)

use crate::api::ApiClient;
use crate::config::AppConfig;
use crate::core::error::Result;
use crate::io::SerialConnection;
use crate::protocol::modbus::read_int32_register;
use crate::protocol::models::*;
use std::time::Duration;
use tracing::{info, warn};
/// Start reading electricity data from the meter and send to backend API.
///
/// This function continuously reads from the electricity meter,
/// displays the data locally, and forwards readings to the backend.
pub async fn read_electricity_data(
    mut connection: SerialConnection,
    api_client: &ApiClient,
    config: &AppConfig,
) -> Result<()> {
    info!("Starting electricity data collection");

    // Try to detect the correct slave ID (or use configured value)
    let slave_id = if let Some(id) = config.modbus_slave_id {
        info!("Using configured Slave ID: 0x{:02X}", id);
        id
    } else {
        detect_slave_id(&mut connection).await.unwrap_or(0x01)
    };
    info!("Using Slave ID: 0x{:02X}", slave_id);

    loop {
        match read_single_measurement_with_slave(&mut connection, slave_id) {
            Ok(reading) => {
                display_reading(&reading);

                // Send reading to backend API (non-blocking, failures are logged)
                if let Err(e) = api_client.send_reading(&reading).await {
                    warn!("Could not send to backend (will retry next cycle): {}", e);
                }
            }
            Err(e) => {
                // Don't crash on read error, just log and retry
                warn!("Error reading from meter: {}", e);
            }
        }

        // Wait before next reading
        tokio::time::sleep(Duration::from_secs(config.reading_interval)).await;
    }
}

/// Display a meter reading in a formatted way
fn display_reading(reading: &ElectricityReading) {
    info!("═══════════════════════════════════════════════════════════════");
    info!("SYSTEM VARIABLES:");
    info!(
        "  Power: {:.2} W | Apparent: {:.2} VA | Reactive: {:.2} var",
        reading.system.power, reading.system.apparent_power, reading.system.reactive_power
    );
    info!(
        "  Voltage L-N: {:.1} V | Voltage L-L: {:.1} V",
        reading.system.voltage_ln, reading.system.voltage_ll
    );
    info!(
        "  Power Factor: {:.3} | Frequency: {:.1} Hz",
        reading.system.power_factor, reading.system.frequency
    );
    info!(
        "  Phase Sequence: {}",
        if reading.system.phase_sequence == 1 {
            "L1-L3-L2"
        } else {
            "L1-L2-L3"
        }
    );

    info!(
        "LINE VOLTAGES: L1-L2: {:.1}V | L2-L3: {:.1}V | L3-L1: {:.1}V",
        reading.line_voltages.l1_l2, reading.line_voltages.l2_l3, reading.line_voltages.l3_l1
    );

    info!(
        "PHASE L1: Voltage: {:.1}V | Current: {:.3}A",
        reading.phase_l1.voltage, reading.phase_l1.current
    );

    info!("ENERGY: Total: {:.2} kWh", reading.total_energy);

    if let Some(et) = &reading.et_series {
        info!(
            "ET SERIES: Neutral: {:.3}A | Run Hours: {:.1}h",
            et.current_neutral, et.run_hours
        );
    }
}

/// Try to detect the correct slave ID by testing common values
async fn detect_slave_id(connection: &mut SerialConnection) -> Option<u8> {
    let common_slave_ids = [0x01, 0x02, 0x0A, 0x0F, 0x14, 0xF7, 0xFE];

    info!("Detecting meter slave ID...");
    for &slave_id in &common_slave_ids {
        if let Ok(value) = read_int32_register(connection, slave_id, 0x0000) {
            if value != 0 {
                info!("Found meter at slave ID 0x{:02X}", slave_id);
                return Some(slave_id);
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    warn!("Could not detect slave ID, defaulting to 0x01");
    None
}

/// Read a single measurement from the meter (all registers)
fn read_single_measurement_with_slave(
    connection: &mut SerialConnection,
    slave_id: u8,
) -> Result<ElectricityReading> {
    // Read total energy (0x0034)
    let total_energy_raw = read_int32_register(connection, slave_id, 0x0034)?;
    let total_energy = (total_energy_raw as f64) / 10.0;

    // Read system measurements
    let voltage_ln_sys = (read_int32_register(connection, slave_id, 0x0102)? as f64) / 10.0;
    let voltage_ll_sys = (read_int32_register(connection, slave_id, 0x0104)? as f64) / 10.0;
    let power_sys = (read_int32_register(connection, slave_id, 0x0106)? as f64) / 10.0;
    let apparent_power_sys = (read_int32_register(connection, slave_id, 0x0108)? as f64) / 10.0;
    let reactive_power_sys = (read_int32_register(connection, slave_id, 0x010A)? as f64) / 10.0;
    let power_factor_sys = (read_int32_register(connection, slave_id, 0x010C)? as f64) / 1000.0;
    let phase_sequence = read_int32_register(connection, slave_id, 0x010E)?;
    let frequency = (read_int32_register(connection, slave_id, 0x0110)? as f64) / 10.0;

    // Read line-to-line voltages
    let voltage_l1_l2 = (read_int32_register(connection, slave_id, 0x011E)? as f64) / 10.0;
    let voltage_l2_l3 = (read_int32_register(connection, slave_id, 0x012C)? as f64) / 10.0;
    let voltage_l3_l1 = (read_int32_register(connection, slave_id, 0x013A)? as f64) / 10.0;

    // Read individual phase L1
    let voltage_l1_n = (read_int32_register(connection, slave_id, 0x0000)? as f64) / 10.0;
    let current_l1 = (read_int32_register(connection, slave_id, 0x000C)? as f64) / 1000.0;

    // Try to read optional ET series measurements
    let current_neutral = read_int32_register(connection, slave_id, 0x00F8)
        .map(|v| (v as f64) / 1000.0)
        .unwrap_or(0.0);

    let run_hours = read_int32_register(connection, slave_id, 0x00FE)
        .map(|v| (v as f64) / 100.0)
        .unwrap_or(0.0);

    let et_series = if current_neutral > 0.0 || run_hours > 0.0 {
        Some(ETSeries {
            current_neutral,
            run_hours,
        })
    } else {
        None
    };

    Ok(ElectricityReading {
        timestamp: chrono::Utc::now(),
        total_energy,
        system: SystemVariables {
            voltage_ln: voltage_ln_sys,
            voltage_ll: voltage_ll_sys,
            power: power_sys,
            apparent_power: apparent_power_sys,
            reactive_power: reactive_power_sys,
            power_factor: power_factor_sys,
            frequency,
            phase_sequence,
        },
        line_voltages: LineVoltages {
            l1_l2: voltage_l1_l2,
            l2_l3: voltage_l2_l3,
            l3_l1: voltage_l3_l1,
        },
        phase_l1: PhaseL1 {
            voltage: voltage_l1_n,
            current: current_l1,
        },
        et_series,
    })
}

/// Test mode: simulate meter readings without physical hardware.
///
/// When an `ApiClient` is supplied, each synthetic reading is also POSTed to
/// the backend so the rest of the stack (gateway → backend → dashboard) can
/// be exercised end-to-end without real hardware.
pub async fn test_read_electricity_data(
    api_client: Option<&ApiClient>,
    interval: u64,
) -> Result<()> {
    info!("Starting simulated electricity data collection (TEST MODE)");

    let mut counter: i32 = 1000;

    loop {
        counter += 5;

        let total_energy = (counter as f64) / 10.0;
        let power = 2500.0 + ((counter % 50) as f64) * 10.0;
        let voltage_ln = 230.0;
        let current_l1 = power / (voltage_ln * 3.0);

        let reading = ElectricityReading {
            timestamp: chrono::Utc::now(),
            total_energy,
            system: SystemVariables {
                voltage_ln,
                voltage_ll: 400.0,
                power,
                apparent_power: power * 1.04,
                reactive_power: power * 0.2,
                power_factor: 0.96,
                frequency: 50.0,
                phase_sequence: 1,
            },
            line_voltages: LineVoltages {
                l1_l2: 400.0,
                l2_l3: 401.0,
                l3_l1: 399.0,
            },
            phase_l1: PhaseL1 {
                voltage: voltage_ln,
                current: current_l1,
            },
            et_series: None,
        };

        info!(
            "Simulated Reading: {:.2} kWh | Power: {:.1} W | Voltage: {:.1} V",
            reading.total_energy, reading.system.power, reading.system.voltage_ln
        );

        if let Some(client) = api_client {
            if let Err(e) = client.send_reading(&reading).await {
                warn!("Could not send simulated reading to backend: {}", e);
            }
        }

        tokio::time::sleep(Duration::from_secs(interval)).await;
    }
}
