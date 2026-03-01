# Windows Build Setup - CRITICAL

## Problem

Your system doesn't have Visual Studio Build Tools or C++ development tools installed.

## Solutions (Pick ONE)

### Option 1: Install Visual Studio Build Tools (Recommended, 5-10 mins)

1. Download: https://visualstudio.microsoft.com/visual-cpp-build-tools/
2. Run the installer
3. Select **"Desktop development with C++"**
4. Click **Install**
5. Restart your computer after installation
6. Try building again: `cargo build`

**After installation, restart PowerShell and try again.**

---

### Option 2: Install MinGW-w64 (Alternative, 10-15 mins)

If you prefer not to install Visual Studio:

```powershell
# Install MinGW-w64 using Chocolatey
choco install mingw

# Add the GNU target to Rust
rustup target add x86_64-pc-windows-gnu

# Update the config file to use GNU
# Edit .cargo/config.toml and change the target line to:
# target = "x86_64-pc-windows-gnu"
```

Then try building: `cargo build --target x86_64-pc-windows-gnu`

---

### Option 3: Use Docker (Alternative)

If you don't want to install tools on your PC:

```bash
docker run --rm -v "$(pwd)":/usr/src rust:latest cargo build --release
```

---

## Verification After Installation

After installing your chosen option, verify it works:

```powershell
# For MSVC:
cl.exe

# For MinGW:
x86_64-w64-mingw32-gcc --version
```

You should see version information (not "command not found").

---

## Then Try Building

```powershell
cd b:\Programming\Dataopsamler\RUST_version
cargo clean
cargo build
```

If successful, you'll see: `Finished ...`

---

## Still Having Issues?

Check these:

1. **Restart PowerShell** after installing build tools
2. **Close and reopen VS Code** if using it
3. **Run as Administrator** if you get permission errors
4. Verify Rust is still working: `rustc --version`

---

## Deployment to Raspberry Pi

You can still develop on PC without these tools if you build Docker images for cross-compilation. See DEVELOPMENT.md for details.
