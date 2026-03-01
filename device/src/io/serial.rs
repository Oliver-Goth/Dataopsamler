//! # Serial Communication Module
//!
//! Handles RS485 serial communication with the electricity meter.
//! This module provides a wrapper around the `serialport` crate with
//! MODBUS RTU-specific timing and buffer management.
//!
//! ## Configuration
//! - Baud Rate: 9600 (configurable via env)
//! - Data Bits: 8
//! - Stop Bits: 1
//! - Parity: None
//! - Timeout: 1000ms

use crate::core::error::{ElectricityReaderError, Result};
use serialport::SerialPort;
use std::io::{Read, Write};
use std::time::Duration;
use tracing::{info, warn};

pub struct SerialConnection {
    port: Box<dyn SerialPort>,
    port_name: String,
}

impl Drop for SerialConnection {
    fn drop(&mut self) {
        info!("Closing serial connection to {}", self.port_name);
    }
}

impl SerialConnection {
    /// Create a new serial connection with retry logic
    pub async fn new(port_name: &str) -> Result<Self> {
        const MAX_RETRIES: u32 = 5;
        const RETRY_DELAY_MS: u64 = 500;

        let mut attempt = 0;
        loop {
            attempt += 1;
            match serialport::new(port_name, 9600)
                .data_bits(serialport::DataBits::Eight)
                .stop_bits(serialport::StopBits::One)
                .parity(serialport::Parity::None)
                .timeout(Duration::from_millis(1000))
                .open()
            {
                Ok(port) => {
                    return Ok(SerialConnection {
                        port,
                        port_name: port_name.to_string(),
                    });
                }
                Err(e) if attempt < MAX_RETRIES => {
                    warn!(
                        "Failed to open port {} (attempt {}/{}): {}. Retrying in {}ms...",
                        port_name, attempt, MAX_RETRIES, e, RETRY_DELAY_MS
                    );
                    tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS)).await;
                }
                Err(e) => {
                    return Err(ElectricityReaderError::SerialPortError(format!(
                        "Failed to open {} after {} attempts: {}",
                        port_name, MAX_RETRIES, e
                    )))
                }
            }
        }
    }

    /// Read data from the serial port
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        self.port
            .read(buffer)
            .map_err(|e| ElectricityReaderError::IoError(e))
    }

    /// Write data to the serial port
    pub fn write(&mut self, data: &[u8]) -> Result<usize> {
        self.port
            .write(data)
            .map_err(|e| ElectricityReaderError::IoError(e))
    }

    /// Flush the serial port
    pub fn flush(&mut self) -> Result<()> {
        self.port
            .flush()
            .map_err(|e| ElectricityReaderError::IoError(e))
    }

    /// Send a modbus query and read response
    pub fn send_modbus_query(&mut self, query: &[u8]) -> Result<Vec<u8>> {
        self.port
            .clear(serialport::ClearBuffer::All)
            .map_err(|e| ElectricityReaderError::SerialPortError(e.to_string()))?;

        self.write(query)?;
        self.flush()?;

        std::thread::sleep(Duration::from_millis(100));

        let mut response = vec![0; 256];
        match self.read(&mut response) {
            Ok(n) => {
                response.truncate(n);
                Ok(response)
            }
            Err(ElectricityReaderError::IoError(io_err))
                if io_err.kind() == std::io::ErrorKind::TimedOut =>
            {
                Ok(vec![])
            }
            Err(e) => Err(e),
        }
    }
}
