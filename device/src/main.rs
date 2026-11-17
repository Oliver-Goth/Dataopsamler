//! # Electricity Meter Reader Application
//!
//! Main entry point for the Carlo Gavazzi EM340 electricity meter reader.
//! This application connects to a 3-phase electricity meter via RS485 serial
//! communication and continuously reads power measurements using MODBUS RTU protocol.
//!
//! ## Features
//! - Auto-detection of meter slave ID
//! - Real-time reading of energy, power, voltage, current, and frequency
//! - Support for both EM and ET series meters
//! - Categorized display of system variables
//! - Test mode for development without hardware
//! - API client for sending readings to the backend
//!
//! ## Usage
//! - Normal mode: `cargo run`
//! - Test mode: `TEST_MODE=1 cargo run`
//!
//! ## Configuration
//! All settings are loaded from environment variables (see `.env.example`).
//!
//! ## Project Structure
//! - `config/`: Application configuration from env vars
//! - `api/`: Backend API client
//! - `core/`: Core application logic and error handling
//! - `protocol/`: Communication protocol and data models
//! - `io/`: RS485 serial communication
//! - `utils/`: Utility functions (reserved for future use)

mod api;
mod config;
mod core;
mod io;
mod protocol;

use config::AppConfig;
use serialport::{SerialPortInfo, SerialPortType};
use std::path::Path;
use tracing::{error, info, warn};

fn stable_usb_serial_path() -> Option<String> {
    let by_id_path = Path::new("/dev/serial/by-id");
    let mut entries = std::fs::read_dir(by_id_path)
        .ok()?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect::<Vec<_>>();

    entries.sort();
    entries
        .into_iter()
        .find_map(|path| path.to_str().map(|path| path.to_string()))
}

fn port_score(port: &SerialPortInfo) -> u8 {
    if matches!(port.port_type, SerialPortType::UsbPort(_)) {
        return 0;
    }

    if port.port_name.starts_with("/dev/ttyUSB") || port.port_name.starts_with("/dev/ttyACM") {
        return 1;
    }

    2
}

fn auto_detect_serial_port() -> Result<String, Box<dyn std::error::Error>> {
    if let Some(path) = stable_usb_serial_path() {
        info!("Auto-detected stable USB serial path: {}", path);
        return Ok(path);
    }

    let mut ports = serialport::available_ports().map_err(|e| {
        error!("Failed to list available ports: {}", e);
        e
    })?;

    if ports.is_empty() {
        error!("No serial ports available. Plug in the RS485 USB adapter or set SERIAL_PORT.");
        return Err("no serial ports available".into());
    }

    ports.sort_by(|left, right| {
        port_score(left)
            .cmp(&port_score(right))
            .then_with(|| left.port_name.cmp(&right.port_name))
    });

    info!("Available serial ports:");
    for port in &ports {
        info!("  - {} ({:?})", port.port_name, port.port_type);
    }

    Ok(ports.first().expect("ports is not empty").port_name.clone())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load config in order: system (/etc/iot-device/config.env) → local (.env) → env vars
    config::load_system_config();
    dotenvy::dotenv().ok();

    // Load configuration from environment
    let config = AppConfig::from_env();

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    info!("Starting Electricity Reader Application");
    info!("Device ID: {}", config.device_id);
    info!("API Base URL: {}", config.api_base_url);

    // Check if test mode is enabled
    if config.test_mode {
        warn!("Running in TEST MODE with simulated meter responses");
        let api_client = api::ApiClient::new(&config);
        if let Err(e) =
            core::reader::test_read_electricity_data(Some(&api_client), config.reading_interval)
                .await
        {
            error!("Error in test mode: {}", e);
        }
        return Ok(());
    }

    // Determine serial port
    let port_name = if let Some(ref port) = config.serial_port {
        port.clone()
    } else {
        auto_detect_serial_port()?
    };

    // Connect and start reading
    match io::SerialConnection::new(&port_name).await {
        Ok(connection) => {
            info!("Connected to {}", port_name);
            info!("Using MODBUS RTU");
            info!("Reading: Energy (0x0034), Power (0x0028), Voltage (0x0000), Current (0x000C)");

            // Create API client for sending data to the backend
            let api_client = api::ApiClient::new(&config);

            // Start reading from the electricity meter
            if let Err(e) =
                core::reader::read_electricity_data(connection, &api_client, &config).await
            {
                error!("Error reading electricity data: {}", e);
            }
        }
        Err(e) => {
            error!("Failed to connect to port {}: {}", port_name, e);
        }
    }

    Ok(())
}
