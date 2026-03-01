//! # I/O Module
//!
//! Handles all input/output operations for the electricity meter reader.
//!
//! ## Modules
//! - `serial`: RS485 serial communication with MODBUS RTU timing

pub mod serial;

// Re-export for convenience
pub use serial::SerialConnection;
