# Electricity Reader - Rust RS485 Application

A Rust application for reading electricity meter data via RS485 USB serial converter on Raspberry Pi (and PC development).

## Features

- Cross-platform serial communication (Windows, Linux, macOS)
- RS485 electricity meter reading support
- Async/await architecture using Tokio
- Structured logging with tracing
- Error handling with custom error types
- MODBUS RTU protocol support (template)

## Hardware Requirements

- Raspberry Pi (4B+ recommended) or PC for development
- USB-to-RS485 converter (e.g., FTDI, CH340)
- RS485-compatible electricity meter

## Setup

### Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Cargo (comes with Rust)

### Building

```bash
cargo build --release
```

### Running

```bash
# Development build with debug logs
RUST_LOG=debug cargo run

# Release build
cargo run --release
```

## Configuration

### Serial Port Settings

The default configuration in `src/serial.rs` is:

- **Baud Rate**: 9600
- **Data Bits**: 8
- **Stop Bits**: 1
- **Parity**: None
- **Timeout**: 5 seconds

Modify these in `SerialConnection::new()` if your meter uses different settings.

### Reading Interval

Change `READING_INTERVAL` in `src/reader.rs` (currently 30 seconds).

## Protocol Implementation

The current implementation includes a template for MODBUS RTU, but you need to customize it based on your specific electricity meter:

1. Consult your meter's documentation for the protocol (MODBUS, IEC 62056-21, etc.)
2. Modify `read_single_measurement()` in `src/reader.rs` to parse the correct response format
3. Update the `ElectricityReading` struct if your meter provides different data

## Raspberry Pi Deployment

### 1. Cross-compile on PC for Raspberry Pi

```bash
# Install ARM target
rustup target add aarch64-unknown-linux-gnu

# Build for Raspberry Pi
cargo build --release --target aarch64-unknown-linux-gnu
```

### 2. Upload and Run on Pi

```bash
# From your PC:
scp target/aarch64-unknown-linux-gnu/release/electricity_reader pi@raspberrypi.local:/home/pi/

# SSH into Pi and run:
./electricity_reader
```

### 3. SystemD Service (Optional)

Create `/etc/systemd/system/electricity-reader.service`:

```ini
[Unit]
Description=Electricity Reader Service
After=network.target

[Service]
Type=simple
User=pi
WorkingDirectory=/home/pi
ExecStart=/home/pi/electricity_reader
Restart=on-failure
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:

```bash
sudo systemctl enable electricity-reader
sudo systemctl start electricity-reader
```

## USB Device Permissions on Raspberry Pi

Add your user to the `dialout` group to access serial ports:

```bash
sudo usermod -a -G dialout $USER
newgrp dialout
```

## Troubleshooting

### No serial ports detected

```bash
# Check available ports
ls /dev/tty* # Linux
Get-Content \\.\COM* # Windows (PowerShell)
```

### Permission denied

On Raspberry Pi, ensure the USB converter has proper permissions:

```bash
sudo chmod 666 /dev/ttyUSB0
```

### Meter not responding

- Verify RS485 wiring (A/B terminals)
- Check baud rate and protocol settings
- Consult meter documentation
- Use tools like `minicom` or `putty` for manual testing

## Project Structure

```
src/
├── main.rs       # Application entry point
├── error.rs      # Custom error types
├── serial.rs     # Serial port communication
└── reader.rs     # Electricity meter reading logic
```

## Dependencies

- **tokio**: Async runtime
- **serialport**: Cross-platform serial communication
- **serde/serde_json**: Serialization
- **tracing**: Structured logging
- **thiserror**: Error handling
- **chrono**: Timestamp handling

## License

MIT

## Contributing

Customize this template based on your specific electricity meter model and protocol requirements.
