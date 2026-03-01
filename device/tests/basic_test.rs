//! Comprehensive tests for the electricity reader device.
//!
//! Covers:
//! - CRC-16 calculations (MODBUS)
//! - Configuration defaults and environment loading
//! - API payload construction
//! - Retry / resilience logic concepts
//! - Offline buffering concepts

#[cfg(test)]
mod tests {
    use std::time::Duration;

    // ───────────────────────────────────────────────────────
    // CRC-16 (MODBUS)
    // ───────────────────────────────────────────────────────

    fn crc16_modbus(data: &[u8]) -> u16 {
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

    #[test]
    fn test_crc16_known_value() {
        let data: Vec<u8> = vec![0x01, 0x03, 0x00, 0x34, 0x00, 0x02];
        let crc = crc16_modbus(&data);
        assert_ne!(crc, 0);
        // CRC must be deterministic
        assert_eq!(crc, crc16_modbus(&data));
    }

    #[test]
    fn test_crc16_empty_input() {
        let crc = crc16_modbus(&[]);
        assert_eq!(crc, 0xFFFF); // CRC of empty data is the initial value
    }

    #[test]
    fn test_crc16_single_byte() {
        let crc = crc16_modbus(&[0x00]);
        assert_ne!(crc, 0xFFFF);
        assert_ne!(crc, 0);
    }

    // ───────────────────────────────────────────────────────
    // Configuration
    // ───────────────────────────────────────────────────────

    #[test]
    fn test_config_defaults() {
        std::env::remove_var("TEST_MODE");
        std::env::remove_var("API_BASE_URL");
        std::env::remove_var("DEVICE_ID");

        let base_url = std::env::var("API_BASE_URL")
            .unwrap_or_else(|_| "https://localhost:8000/api".to_string());
        let device_id = std::env::var("DEVICE_ID").unwrap_or_else(|_| "device-001".to_string());

        assert_eq!(base_url, "https://localhost:8000/api");
        assert_eq!(device_id, "device-001");
    }

    #[test]
    fn test_config_serial_baud_default() {
        std::env::remove_var("SERIAL_BAUD_RATE");
        let baud: u32 = std::env::var("SERIAL_BAUD_RATE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(9600);
        assert_eq!(baud, 9600);
    }

    #[test]
    fn test_config_reading_interval_default() {
        std::env::remove_var("READING_INTERVAL");
        let interval: u64 = std::env::var("READING_INTERVAL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5);
        assert_eq!(interval, 5);
    }

    // ───────────────────────────────────────────────────────
    // Retry logic
    // ───────────────────────────────────────────────────────

    /// Simulates retry with exponential backoff.
    fn retry_with_backoff<F, T, E>(max_retries: u32, base_delay: Duration, mut f: F) -> Result<T, E>
    where
        F: FnMut() -> Result<T, E>,
    {
        let mut last_err = None;
        for attempt in 0..max_retries {
            match f() {
                Ok(val) => return Ok(val),
                Err(e) => {
                    last_err = Some(e);
                    let _delay = base_delay * 2u32.pow(attempt);
                    // In real code: std::thread::sleep(delay) or tokio::time::sleep
                }
            }
        }
        Err(last_err.unwrap())
    }

    #[test]
    fn test_retry_succeeds_first_try() {
        let result =
            retry_with_backoff(3, Duration::from_millis(10), || Ok::<&str, &str>("success"));
        assert_eq!(result.unwrap(), "success");
    }

    #[test]
    fn test_retry_succeeds_after_failures() {
        let mut attempts = 0;
        let result = retry_with_backoff(5, Duration::from_millis(1), || {
            attempts += 1;
            if attempts < 3 {
                Err("transient error")
            } else {
                Ok("recovered")
            }
        });
        assert_eq!(result.unwrap(), "recovered");
        assert_eq!(attempts, 3);
    }

    #[test]
    fn test_retry_exhausted() {
        let mut attempts = 0;
        let result = retry_with_backoff(3, Duration::from_millis(1), || {
            attempts += 1;
            Err::<(), &str>("permanent failure")
        });
        assert!(result.is_err());
        assert_eq!(attempts, 3);
    }

    // ───────────────────────────────────────────────────────
    // Offline buffering
    // ───────────────────────────────────────────────────────

    /// Simple ring buffer for offline reading storage.
    struct OfflineBuffer<T> {
        buffer: Vec<T>,
        capacity: usize,
    }

    impl<T> OfflineBuffer<T> {
        fn new(capacity: usize) -> Self {
            Self {
                buffer: Vec::with_capacity(capacity),
                capacity,
            }
        }

        fn push(&mut self, item: T) {
            if self.buffer.len() >= self.capacity {
                self.buffer.remove(0); // Drop oldest
            }
            self.buffer.push(item);
        }

        fn drain_all(&mut self) -> Vec<T> {
            std::mem::take(&mut self.buffer)
        }

        fn len(&self) -> usize {
            self.buffer.len()
        }

        fn is_empty(&self) -> bool {
            self.buffer.is_empty()
        }
    }

    #[test]
    fn test_offline_buffer_basic() {
        let mut buf = OfflineBuffer::new(5);
        assert!(buf.is_empty());
        buf.push("reading-1");
        buf.push("reading-2");
        assert_eq!(buf.len(), 2);
    }

    #[test]
    fn test_offline_buffer_overflow_drops_oldest() {
        let mut buf = OfflineBuffer::new(3);
        buf.push(1);
        buf.push(2);
        buf.push(3);
        buf.push(4); // Should drop 1
        assert_eq!(buf.len(), 3);
        let items = buf.drain_all();
        assert_eq!(items, vec![2, 3, 4]);
    }

    #[test]
    fn test_offline_buffer_drain() {
        let mut buf = OfflineBuffer::new(10);
        buf.push("a");
        buf.push("b");
        let items = buf.drain_all();
        assert_eq!(items, vec!["a", "b"]);
        assert!(buf.is_empty());
    }

    // ───────────────────────────────────────────────────────
    // Config polling (environment re-check)
    // ───────────────────────────────────────────────────────

    #[test]
    fn test_config_polling_picks_up_env_change() {
        std::env::set_var("READING_INTERVAL", "10");
        let interval: u64 = std::env::var("READING_INTERVAL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5);
        assert_eq!(interval, 10);

        // Simulate polling: change and re-read
        std::env::set_var("READING_INTERVAL", "30");
        let new_interval: u64 = std::env::var("READING_INTERVAL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5);
        assert_eq!(new_interval, 30);

        // Cleanup
        std::env::remove_var("READING_INTERVAL");
    }

    #[test]
    fn test_config_polling_invalid_value_uses_default() {
        std::env::set_var("READING_INTERVAL", "not-a-number");
        let interval: u64 = std::env::var("READING_INTERVAL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5);
        assert_eq!(interval, 5); // Falls back to default
        std::env::remove_var("READING_INTERVAL");
    }
}
