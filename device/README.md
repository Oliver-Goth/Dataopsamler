# Device — Electricity Meter Reader

Rust application for reading Carlo Gavazzi EM340 electricity meters via RS485/MODBUS RTU on Raspberry Pi.

## Architecture

```
src/
├── main.rs              # Entry point, initialization
├── config/              # Environment-based configuration
├── api/                 # HTTP client for backend API
├── core/                # Business logic & error handling
│   ├── error.rs         # Custom error types
│   └── reader.rs        # Meter reading loop & display
├── io/                  # Hardware I/O
│   └── serial.rs        # RS485 serial communication
└── protocol/            # Protocol layer
    ├── modbus.rs         # MODBUS RTU implementation
    ├── models.rs         # Data structures
    └── protocol_examples.rs  # Reference examples
```

## Quick Start

```bash
# Copy and configure environment
cp .env.example .env
# Edit .env with your serial port and API settings

# Build
cargo build

# Run in test mode (no hardware needed)
TEST_MODE=1 cargo run

# Run in production mode
cargo run --release
```

## Configuration

All configuration is loaded from environment variables. See `.env.example` for all options:

| Variable           | Description               | Default                      |
| ------------------ | ------------------------- | ---------------------------- |
| `TEST_MODE`        | Enable simulated readings | unset                        |
| `SERIAL_PORT`      | Serial port name          | auto-detect                  |
| `SERIAL_BAUD_RATE` | Baud rate                 | 9600                         |
| `MODBUS_SLAVE_ID`  | Override slave ID         | auto-detect                  |
| `READING_INTERVAL` | Seconds between reads     | 5                            |
| `API_BASE_URL`     | Backend API URL           | `https://localhost:8000/api` |
| `API_KEY`          | Device authentication key | unset                        |
| `DEVICE_ID`        | Unique device identifier  | `device-001`                 |

## Data Flow

```
Electricity Meter → RS485 → MODBUS RTU → Device App → HTTPS → Backend API
```

The device **never** connects directly to a database. All data is sent to the backend API via authenticated HTTPS requests.

## Cross-Compilation for Raspberry Pi

The CI and release ARM64 builds run on Ubuntu 24.04 to keep the cross-compilation packages on a stable Ubuntu release.

```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
scp target/aarch64-unknown-linux-gnu/release/electricity_reader pi@raspberrypi.local:~/
```

## Testing

```bash
cargo test
```
