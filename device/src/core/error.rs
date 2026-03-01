//! # Error Types
//!
//! Custom error types for the electricity reader application.
//! Provides a unified error type that wraps common error sources:
//!
//! - Serial port errors (connection, communication)
//! - I/O errors (file system, network)

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ElectricityReaderError {
    #[error("Serial port error: {0}")]
    SerialPortError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

impl From<serialport::Error> for ElectricityReaderError {
    fn from(err: serialport::Error) -> Self {
        ElectricityReaderError::SerialPortError(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ElectricityReaderError>;
