# Development Setup Guide

## Prerequisites for PC Development

### Windows

1. **Install Rust**

   ```powershell
   # Download and install from https://rustup.rs/
   # Or via Chocolatey:
   choco install rust
   ```

2. **Install Build Tools** (Choose ONE)

   **Option A: Visual Studio Build Tools (Recommended)**
   - Download from: https://visualstudio.microsoft.com/visual-cpp-build-tools/
   - Install with "Desktop development with C++"

   **Option B: MinGW-w64 (Alternative)**

   ```powershell
   # Install MinGW-w64
   choco install mingw

   # Add Rust GNU toolchain
   rustup target add x86_64-pc-windows-gnu
   ```

3. **USB Serial Driver**
   - Install drivers for your USB-to-RS485 converter
   - Common: FTDI VCP drivers or CH340 drivers
   - Test with Device Manager to find COM port

### Linux / Raspberry Pi

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Install build essentials
sudo apt-get update
sudo apt-get install build-essential

# Add user to dialout group for serial port access
sudo usermod -a -G dialout $USER
newgrp dialout

# If cross-compiling for ARM from x86_64:
rustup target add aarch64-unknown-linux-gnu
sudo apt-get install gcc-aarch64-linux-gnu
```

### macOS

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install build tools
xcode-select --install
```

## Testing Serial Connection

### Windows (PowerShell)

```powershell
# List COM ports
[System.IO.Ports.SerialPort]::GetPortNames()

# Monitor data (using mode command)
mode COM3
```

### Linux/macOS

```bash
# List serial ports
ls -la /dev/tty*

# Monitor with minicom (install if needed)
sudo apt-get install minicom
sudo minicom -D /dev/ttyUSB0 -b 9600

# Or use screen
sudo screen /dev/ttyUSB0 9600
```

## Project Structure

```
electricity_reader/
├── Cargo.toml              # Project manifest & dependencies
├── Cargo.lock              # Lock file (auto-generated)
├── README.md              # Project documentation
├── .cargo/
│   └── config.toml        # Cargo configuration
├── src/
│   ├── main.rs            # Entry point
│   ├── error.rs           # Error types
│   ├── serial.rs          # Serial communication
│   └── reader.rs          # Meter reading logic
└── target/                # Build outputs (auto-generated)
```

## Building & Running

### Development

```bash
# Check without compiling
cargo check

# Build debug version
cargo build

# Run with debug logging
RUST_LOG=debug cargo run

# Run with info logging
RUST_LOG=info cargo run

# Build release version (optimized)
cargo build --release
```

### Release Build

```bash
cargo build --release
# Binary at: target/release/electricity_reader.exe (Windows)
# Binary at: target/release/electricity_reader (Linux/macOS)
```

## Debugging

### Using rust-gdb/lldb

```bash
# Linux/macOS
rust-gdb ./target/debug/electricity_reader

# Windows (requires debugging setup)
cargo build
rust-lldb ./target/debug/electricity_reader.exe
```

### Logging

The application uses the `tracing` crate. Control verbosity with `RUST_LOG`:

```bash
RUST_LOG=trace cargo run      # Most verbose
RUST_LOG=debug cargo run      # Debug info
RUST_LOG=info cargo run       # Info only
RUST_LOG=warn cargo run       # Warnings only
RUST_LOG=error cargo run      # Errors only

# Module-specific logging
RUST_LOG=electricity_reader=debug cargo run
```

## Cross-Compilation

### Compile on Windows/Linux for Raspberry Pi (ARM64)

```bash
# Add ARM target
rustup target add aarch64-unknown-linux-gnu

# On Linux:
sudo apt-get install gcc-aarch64-linux-gnu

# Build for Pi
cargo build --release --target aarch64-unknown-linux-gnu

# Binary location:
# target/aarch64-unknown-linux-gnu/release/electricity_reader
```

### Upload to Raspberry Pi

```bash
scp target/aarch64-unknown-linux-gnu/release/electricity_reader \
    pi@raspberrypi.local:/tmp/

# SSH into Pi
ssh pi@raspberrypi.local

# Make executable and test
chmod +x /tmp/electricity_reader
/tmp/electricity_reader
```

## Common Issues

### `link.exe not found` on Windows

Use the GNU toolchain configuration already in `.cargo/config.toml`, or install MSVC Build Tools.

### Serial port permission denied

```bash
# Linux
sudo chmod 666 /dev/ttyUSB0

# Or add user to group (permanent)
sudo usermod -a -G dialout $USER
newgrp dialout
```

### Dependencies won't compile

```bash
# Clean and rebuild
cargo clean
cargo build
```

### Meter not responding

- Check physical RS485 A/B connections
- Verify baud rate matches meter (usually 9600)
- Test with minicom/putty first
- Check if USB converter needs drivers

## Tips

1. **Always test serial communication manually first** before developing
2. **Check your meter's documentation** for exact protocol details
3. **Use `cargo check`** for quick syntax checks without full compilation
4. **Monitor `/dev/ttyUSB0` with `cat`** to see raw data from meter
5. **Run with `RUST_LOG=debug`** for detailed troubleshooting

## Next Steps

1. Identify your meter's protocol (MODBUS RTU, IEC 62056-21, etc.)
2. Update `read_single_measurement()` in `src/reader.rs` with correct parsing
3. Adjust serial port settings in `src/serial.rs` if needed
4. Test thoroughly on development machine before deploying to Pi
5. Set up SystemD service for automatic startup on Pi
