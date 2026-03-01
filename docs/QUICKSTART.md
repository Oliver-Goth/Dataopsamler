# Quick Start Guide

## 5-Minute Setup

### 1. Prerequisites Check

```bash
# Verify Rust is installed
rustc --version
cargo --version
```

### 2. Build the Project

```bash
cd b:\Programming\Dataopsamler\RUST_version
cargo build
```

### 3. List Serial Ports

```powershell
# Windows - PowerShell
[System.IO.Ports.SerialPort]::GetPortNames()

# Should show something like: COM3, COM4, etc.
```

### 4. Run the Application

```bash
# With debug logging
RUST_LOG=debug cargo run

# Or run the compiled binary directly (after building)
.\target\debug\electricity_reader.exe
```

## Project Structure Overview

```
src/
├── main.rs           ← Entry point, port discovery
├── error.rs          ← Error handling
├── serial.rs         ← Serial port communication wrapper
├── reader.rs         ← Electricity meter reading logic (CUSTOMIZE THIS)
└── protocol_examples.rs  ← Examples for different meter protocols
```

## What You Need to Customize

### 1. **Identify Your Meter's Protocol**

- Read your meter's documentation or manual
- Common protocols: MODBUS RTU, IEC 62056-21, or proprietary ASCII
- Examples in `src/protocol_examples.rs`

### 2. **Update `src/reader.rs`**

- Modify `read_single_measurement()` function
- Replace the template MODBUS query with your meter's protocol
- Parse the response correctly

### 3. **Adjust Serial Settings (if needed)**

- Open `src/serial.rs`
- Check if your meter needs different baud rate (default: 9600)
- Adjust `DataBits`, `StopBits`, `Parity` if required

### 4. **Update Reading Interval**

- Change `READING_INTERVAL` in `src/reader.rs` (currently 30 seconds)

## Testing the Connection

### Manual Serial Testing (Recommended First Step)

**Windows** (PuTTY or Device Manager):

```
- Open Device Manager
- Find your USB-to-RS485 converter
- Note the COM port (e.g., COM3)
- Test with PuTTY at 9600 baud
```

**Linux/Raspberry Pi**:

```bash
# Test with minicom
sudo minicom -D /dev/ttyUSB0 -b 9600

# Or monitor with cat
cat /dev/ttyUSB0
```

## Deploying to Raspberry Pi

### Build for ARM64

```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

### Transfer to Pi

```bash
scp target/aarch64-unknown-linux-gnu/release/electricity_reader \
    pi@raspberrypi.local:/home/pi/electricity_reader
```

### Run on Pi

```bash
ssh pi@raspberrypi.local
chmod +x ~/electricity_reader
RUST_LOG=info ~/electricity_reader
```

### Auto-start with SystemD

```bash
# Create service file
sudo nano /etc/systemd/system/electricity-reader.service

# Paste content from README.md
# Enable and start
sudo systemctl enable electricity-reader
sudo systemctl start electricity-reader

# Monitor logs
sudo journalctl -u electricity-reader -f
```

## Common Issues

| Problem                     | Solution                                               |
| --------------------------- | ------------------------------------------------------ |
| "No serial ports available" | Check USB connection, driver installation              |
| "Port already in use"       | Close PuTTY or other terminal apps using the port      |
| "Permission denied" (Linux) | Run `sudo usermod -a -G dialout $USER`                 |
| Meter not responding        | Verify RS485 A/B wiring, check baud rate               |
| Build fails (Windows)       | Install Visual Studio Build Tools or use GNU toolchain |

## Key Files Reference

- [README.md](README.md) - Full documentation
- [DEVELOPMENT.md](DEVELOPMENT.md) - Development environment setup
- [src/protocol_examples.rs](src/protocol_examples.rs) - Protocol implementation templates
- [Cargo.toml](Cargo.toml) - Dependencies and project configuration

## Next Steps

1. **Test your serial connection manually** (use PuTTY/minicom)
2. **Identify meter protocol** (check meter manual)
3. **Update `reader.rs`** with correct protocol parsing
4. **Test on PC** before deploying to Pi
5. **Set up SystemD service** for auto-start on Pi

## Troubleshooting Commands

```bash
# See all available cargo commands
cargo --help

# Check for compilation errors without building
cargo check

# Clean build artifacts
cargo clean

# Build optimized release version
cargo build --release

# View dependency tree
cargo tree

# Format code
cargo fmt

# Lint code
cargo clippy

# Run tests (if any)
cargo test
```

## Support

For meter-specific protocol details, check:

- Your meter's manual
- Meter manufacturer's documentation
- `src/protocol_examples.rs` for templates
- Rust serialport crate: https://docs.rs/serialport/
