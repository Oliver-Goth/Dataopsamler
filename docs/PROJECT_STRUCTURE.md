# Project Structure

This document describes the organization of the Carlo Gavazzi EM340 Electricity Meter Reader codebase.

## Directory Layout

```
src/
├── main.rs                     # Application entry point
├── core/                       # Core application logic
│   ├── mod.rs                  # Core module exports
│   ├── error.rs               # Custom error types
│   └── reader.rs              # High-level meter reading logic
├── io/                         # Input/Output operations
│   ├── mod.rs                  # I/O module exports
│   └── serial.rs              # RS485 serial communication
├── protocol/                   # Protocol implementation
│   ├── mod.rs                  # Protocol module exports
│   ├── modbus.rs              # MODBUS RTU protocol (CRC, register reading)
│   ├── models.rs              # Data structures for meter readings
│   └── protocol_examples.rs   # Reference implementations (not actively used)
├── config/                     # Configuration (reserved for future use)
└── utils/                      # Utility functions (reserved for future use)
```

## Module Descriptions

### Main Entry Point

#### `main.rs`
- Application entry point
- Module coordination and initialization
- Serial port discovery
- Test mode support
- Connection management

### Core Module (`core/`)

Contains the core business logic and error handling of the application.

#### `error.rs`
- Custom error types (`ElectricityReaderError`)
- Error conversion traits
- Unified error handling with Result type

#### `reader.rs`
- High-level meter reading orchestration
- Slave ID auto-detection
- Continuous reading loop (5 second interval)
- Formatted categorical output display
- Register-to-value conversion and data aggregation

### I/O Module (`io/`)

Handles all input/output operations with the physical meter hardware.

#### `serial.rs`
- RS485 serial communication wrapper
- MODBUS timing management (100ms response wait)
- Buffer management and clearing
- Automatic port cleanup on Drop
- Query/response interface

### Protocol Module (`protocol/`)

Encapsulates all protocol-specific implementation details.

#### `modbus.rs`

- MODBUS RTU protocol implementation
- CRC-16 calculation (polynomial 0xA001)
- INT32 register reading (2 words, high word only)
- INT16 register reading (1 word)
- Query/response parsing with validation

#### `models.rs`
- Data structure definitions:
  - `SystemVariables`: System-level measurements
  - `LineVoltages`: 3-phase L-L voltages
  - `PhaseL1`: Individual phase data
  - `ETSeries`: Optional ET series measurements
  - `ElectricityReading`: Top-level reading container

#### `protocol_examples.rs`
- Reference implementations for various protocols
- Example code for IEC 62056-21, ASCII protocols
- Not actively used in current application
- Provided for reference when adding new meter types

#### `mod.rs`
- Module organization and public API
- Re-exports of commonly used types
- Re-exports for convenience

## Data Flow

```
main.rs
  ↓
core::reader (read_electricity_data)
  ↓
core::reader (read_single_measurement_with_slave)
  ↓
protocol::modbus (read_int32_register, read_int16_register)
  ↓
io::serial (send_modbus_query)
  ↓
RS485 Hardware
  ↓
Carlo Gavazzi EM340 Meter
```

## Key Design Decisions

1. **Layered Architecture**: Clear separation between core logic, I/O, and protocol layers
2. **Protocol Separation**: All protocol-specific code isolated in `protocol/` module
3. **I/O Abstraction**: Serial communication abstracted in `io/` module
4. **Model-Driven**: Data structures in `protocol/models` drive the application design
5. **Async/Await**: Uses Tokio for async serial I/O and non-blocking operations
6. **Error Propagation**: Uses `Result<T>` and `?` operator for clean error handling
7. **Modular Organization**: Each module has clear responsibility and minimal coupling

## Future Expansion

Reserved directories for planned features:

- `config/`: Configuration file support, settings management
- `utils/`: Shared utility functions, helpers
- Additional protocol support in `protocol/` for other meter types

## Building and Running

```bash
# Build the project
cargo build

# Run in normal mode
cargo run

# Run in test mode (simulated data)
TEST_MODE=1 cargo run

# Build optimized release version
cargo build --release
```

## Dependencies

See `Cargo.toml` for the complete list of dependencies:

- `tokio`: Async runtime
- `serialport`: Serial communication
- `tracing`: Logging framework
- `chrono`: Timestamps
- `thiserror`: Error handling
