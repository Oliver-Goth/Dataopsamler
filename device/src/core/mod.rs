//! # Core Module
//!
//! Contains core application logic and error handling.
//!
//! ## Modules
//! - `error`: Custom error types and error handling
//! - `reader`: High-level meter reading logic and orchestration
//!
//! This module contains the business logic of the application,
//! coordinating between protocol implementation and I/O operations.

pub mod error;
pub mod reader;

// Re-export for convenience
pub use error::{ElectricityReaderError, Result};
