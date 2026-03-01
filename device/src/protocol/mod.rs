//! # Protocol Module
//!
//! Contains all protocol-related code for communicating with electricity meters.
//!
//! ## Modules
//! - `modbus`: MODBUS RTU protocol implementation (CRC, register reading)
//! - `models`: Data structures for meter readings
//! - `protocol_examples`: Reference implementations for various protocols

pub mod modbus;
pub mod models;
pub mod protocol_examples;

pub use models::{ETSeries, ElectricityReading, LineVoltages, PhaseL1, SystemVariables};
