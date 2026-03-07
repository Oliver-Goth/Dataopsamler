//! # MODBUS RTU Protocol Implementation
//!
//! This module implements the MODBUS RTU protocol for communicating with
//! Carlo Gavazzi EM340 electricity meters over RS485 serial.
//!
//! ## Protocol Details
//! - Function Code: 0x03 (Read Holding Registers)
//! - Data Format: Big-endian (network byte order)
//! - CRC: MODBUS CRC-16 (polynomial 0xA001)

use crate::core::error::Result;
use crate::io::SerialConnection;
use tracing::warn;

/// Calculate CRC16 for MODBUS RTU
pub fn calculate_crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for byte in data {
        crc ^= *byte as u16;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xA001;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}

/// Read a 32-bit integer register from the meter
pub fn read_int32_register(
    connection: &mut SerialConnection,
    slave_id: u8,
    register_address: u16,
) -> Result<i32> {
    let addr_hi = ((register_address >> 8) & 0xFF) as u8;
    let addr_lo = (register_address & 0xFF) as u8;

    let query_without_crc = [slave_id, 0x03, addr_hi, addr_lo, 0x00, 0x02];
    let crc = calculate_crc16(&query_without_crc);
    let mut query = vec![slave_id, 0x03, addr_hi, addr_lo, 0x00, 0x02];
    query.push((crc & 0xFF) as u8);
    query.push(((crc >> 8) & 0xFF) as u8);

    let response = connection.send_modbus_query(&query)?;

    if response.is_empty() {
        warn!(
            "No response from meter for register 0x{:04X}",
            register_address
        );
        return Ok(0);
    }

    if response.len() < 7 {
        warn!("Response too short: {} bytes", response.len());
        return Ok(0);
    }

    if response[0] != slave_id {
        warn!(
            "Slave ID mismatch: sent 0x{:02X}, got 0x{:02X}",
            slave_id, response[0]
        );
        return Ok(0);
    }

    if response[1] != 0x03 {
        warn!("Invalid function code in response: 0x{:02X}", response[1]);
        return Ok(0);
    }

    let byte_count = response[2] as usize;
    if response.len() < 5 + byte_count {
        warn!(
            "Response incomplete: expected {} bytes, got {}",
            5 + byte_count,
            response.len()
        );
        return Ok(0);
    }

    // Verify CRC
    let crc_in_response =
        ((response[response.len() - 1] as u16) << 8) | (response[response.len() - 2] as u16);
    let crc_calculated = calculate_crc16(&response[0..response.len() - 2]);
    if crc_in_response != crc_calculated {
        warn!(
            "CRC mismatch: got 0x{:04X}, expected 0x{:04X}",
            crc_in_response, crc_calculated
        );
    }

    let data = &response[3..3 + byte_count];

    if data.len() >= 4 {
        let value = i16::from_be_bytes([data[0], data[1]]) as i32;
        Ok(value)
    } else {
        warn!(
            "Invalid data format for register 0x{:04X}",
            register_address
        );
        Ok(0)
    }
}

/// Read a 16-bit integer register from the meter (single word)
#[allow(dead_code)]
pub fn read_int16_register(
    connection: &mut SerialConnection,
    slave_id: u8,
    register_address: u16,
) -> Result<i16> {
    let addr_hi = ((register_address >> 8) & 0xFF) as u8;
    let addr_lo = (register_address & 0xFF) as u8;

    let query_without_crc = [slave_id, 0x03, addr_hi, addr_lo, 0x00, 0x01];
    let crc = calculate_crc16(&query_without_crc);
    let mut query = vec![slave_id, 0x03, addr_hi, addr_lo, 0x00, 0x01];
    query.push((crc & 0xFF) as u8);
    query.push(((crc >> 8) & 0xFF) as u8);

    let response = connection.send_modbus_query(&query)?;

    if response.is_empty() {
        warn!(
            "No response from meter for register 0x{:04X}",
            register_address
        );
        return Ok(0);
    }

    if response.len() < 7 {
        warn!("Response too short: {} bytes", response.len());
        return Ok(0);
    }

    if response[0] != slave_id || response[1] != 0x03 {
        return Ok(0);
    }

    let byte_count = response[2] as usize;
    if response.len() < 5 + byte_count || byte_count < 2 {
        return Ok(0);
    }

    let data = &response[3..3 + byte_count];
    let value = i16::from_be_bytes([data[0], data[1]]);
    Ok(value)
}
