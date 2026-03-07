#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════
# IoT Device — Terminal Installer
# ═══════════════════════════════════════════════════════════════
# Downloads the electricity_reader binary from GitHub releases,
# guides the user through device setup, stores config securely,
# creates a systemd service, and self-deletes when complete.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Oliver-Goth/Dataopsamler/main/device/install.sh | sudo bash
#   — or —
#   wget -qO- https://raw.githubusercontent.com/Oliver-Goth/Dataopsamler/main/device/install.sh | sudo bash
#
# Requires: bash, curl/wget, systemd, root privileges
# ═══════════════════════════════════════════════════════════════

set -euo pipefail

# ── Constants ────────────────────────────────────────────────
REPO="Oliver-Goth/Dataopsamler"
BINARY_NAME="electricity_reader"
DEFAULT_INSTALL_DIR="/opt/iot-device"
CONFIG_DIR="/etc/iot-device"
CONFIG_FILE="${CONFIG_DIR}/config.env"
SERVICE_NAME="iot-device"
SERVICE_FILE="/etc/systemd/system/${SERVICE_NAME}.service"
LOG_DIR="/var/log/iot-device"
SELF_PATH="$(realpath "${BASH_SOURCE[0]:-}" 2>/dev/null || echo "")"

# ── Colors (minimal) ────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# ── Helpers ──────────────────────────────────────────────────
info()  { echo -e "${CYAN}[INFO]${NC}  $*"; }
ok()    { echo -e "${GREEN}[OK]${NC}    $*"; }
warn()  { echo -e "${YELLOW}[WARN]${NC}  $*"; }
fail()  { echo -e "${RED}[ERROR]${NC} $*"; exit 1; }

prompt() {
    local var_name="$1" prompt_text="$2" default="${3:-}"
    local input
    if [ -n "$default" ]; then
        read -rp "$(echo -e "${BOLD}${prompt_text}${NC} [${default}]: ")" input
        eval "$var_name=\"${input:-$default}\""
    else
        while true; do
            read -rp "$(echo -e "${BOLD}${prompt_text}${NC}: ")" input
            [ -n "$input" ] && break
            echo "  Value cannot be empty."
        done
        eval "$var_name=\"$input\""
    fi
}

prompt_optional() {
    local var_name="$1" prompt_text="$2"
    local input
    read -rp "$(echo -e "${BOLD}${prompt_text}${NC} (press Enter to skip): ")" input
    eval "$var_name=\"$input\""
}

prompt_secret() {
    local var_name="$1" prompt_text="$2"
    local input
    while true; do
        read -srp "$(echo -e "${BOLD}${prompt_text}${NC}: ")" input
        echo
        [ -n "$input" ] && break
        echo "  Value cannot be empty."
    done
    eval "$var_name=\"$input\""
}

confirm() {
    local input
    read -rp "$(echo -e "${BOLD}$1${NC} [Y/n]: ")" input
    [[ "${input,,}" != "n" ]]
}

# ══════════════════════════════════════════════════════════════
# Pre-flight checks
# ══════════════════════════════════════════════════════════════
echo
echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
echo -e "${BOLD}       IoT Device — Installer v1.0                 ${NC}"
echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
echo

[ "$(id -u)" -eq 0 ] || fail "This installer must be run as root (use sudo)"

# Check required tools
for cmd in curl grep sed systemctl; do
    command -v "$cmd" >/dev/null 2>&1 || fail "Required command '$cmd' not found"
done

# Check architecture
ARCH="$(uname -m)"
case "$ARCH" in
    aarch64|arm64) ARCH_LABEL="ARM64 (aarch64)" ;;
    x86_64)        ARCH_LABEL="x86_64" ;;
    *)             fail "Unsupported architecture: $ARCH. This installer supports aarch64 and x86_64." ;;
esac
info "Detected architecture: ${ARCH_LABEL}"

# ══════════════════════════════════════════════════════════════
# Step 1: Choose installation directory
# ══════════════════════════════════════════════════════════════
echo
echo -e "${BOLD}── Step 1/4: Installation Directory ──${NC}"
prompt INSTALL_DIR "Install directory" "$DEFAULT_INSTALL_DIR"

if [ -d "$INSTALL_DIR" ] && [ -f "${INSTALL_DIR}/${BINARY_NAME}" ]; then
    warn "Existing installation found at ${INSTALL_DIR}"
    confirm "Overwrite existing installation?" || fail "Aborted by user"
fi

mkdir -p "$INSTALL_DIR"
ok "Install directory: ${INSTALL_DIR}"

# ══════════════════════════════════════════════════════════════
# Step 2: Download binary
# ══════════════════════════════════════════════════════════════
echo
echo -e "${BOLD}── Step 2/4: Download Binary ──${NC}"

# Try to get latest artifact from GitHub Actions via gh CLI,
# otherwise fall back to GitHub Releases.
DOWNLOADED=false

# Method 1: GitHub Releases (preferred for production)
info "Checking GitHub Releases for latest binary..."
RELEASE_URL=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null \
    | grep -o "\"browser_download_url\": *\"[^\"]*${BINARY_NAME}[^\"]*\"" \
    | head -1 \
    | sed 's/"browser_download_url": *"//;s/"$//' || true)

if [ -n "$RELEASE_URL" ]; then
    info "Downloading from release: ${RELEASE_URL}"
    curl -fsSL -o "${INSTALL_DIR}/${BINARY_NAME}" "$RELEASE_URL" && DOWNLOADED=true
fi

# Method 2: GitHub CLI artifact download
if [ "$DOWNLOADED" = false ] && command -v gh >/dev/null 2>&1; then
    info "No release found. Trying GitHub Actions artifact via 'gh' CLI..."
    TMPDIR_DL="$(mktemp -d)"
    if gh run download --repo "$REPO" --name device-arm64 --dir "$TMPDIR_DL" 2>/dev/null; then
        if [ -f "${TMPDIR_DL}/${BINARY_NAME}" ]; then
            cp "${TMPDIR_DL}/${BINARY_NAME}" "${INSTALL_DIR}/${BINARY_NAME}"
            DOWNLOADED=true
            ok "Downloaded from GitHub Actions artifact"
        fi
    fi
    rm -rf "$TMPDIR_DL"
fi

# Method 3: Direct URL (user provides)
if [ "$DOWNLOADED" = false ]; then
    warn "Could not auto-download binary."
    echo "  Options:"
    echo "    a) Provide a direct download URL"
    echo "    b) Copy the binary manually to ${INSTALL_DIR}/${BINARY_NAME}"
    echo
    read -rp "$(echo -e "${BOLD}Enter download URL (or press Enter to skip):${NC} ")" MANUAL_URL
    if [ -n "$MANUAL_URL" ]; then
        curl -fsSL -o "${INSTALL_DIR}/${BINARY_NAME}" "$MANUAL_URL" && DOWNLOADED=true
    fi
fi

if [ "$DOWNLOADED" = false ]; then
    if [ ! -f "${INSTALL_DIR}/${BINARY_NAME}" ]; then
        fail "Binary not found at ${INSTALL_DIR}/${BINARY_NAME}. Please copy it manually and re-run."
    else
        info "Using existing binary at ${INSTALL_DIR}/${BINARY_NAME}"
    fi
fi

chmod +x "${INSTALL_DIR}/${BINARY_NAME}"
ok "Binary installed: ${INSTALL_DIR}/${BINARY_NAME}"

# ══════════════════════════════════════════════════════════════
# Step 3: Device Configuration
# ══════════════════════════════════════════════════════════════
echo
echo -e "${BOLD}── Step 3/4: Device Configuration ──${NC}"
echo

# 3a. Device identity
echo -e "${BOLD}  3a. Device Identity${NC}"
prompt DEVICE_ID "  Device name (unique ID)" "device-001"
prompt_optional DEVICE_DESCRIPTION "  Device description"
ok "Device: ${DEVICE_ID}${DEVICE_DESCRIPTION:+ — $DEVICE_DESCRIPTION}"
echo

# 3b. Authentication
echo -e "${BOLD}  3b. Authentication${NC}"
echo "  The device authenticates to the backend using an API key."
echo "  This key must match the API_KEY configured on the server."
echo
prompt_secret API_KEY "  API key (shared secret)"
prompt API_URL "  Backend API URL" "https://localhost/api"
ok "API endpoint: ${API_URL}"
echo

# 3c. Network configuration
echo -e "${BOLD}  3c. Network Connection${NC}"
echo "  How is this device connected to the network?"
echo
echo "    1) Ethernet (already connected, no setup needed)"
echo "    2) Wi-Fi (configure wireless connection)"
echo
read -rp "$(echo -e "${BOLD}  Choose [1/2]:${NC} ")" NET_CHOICE

WIFI_CONFIGURED=false
case "$NET_CHOICE" in
    2)
        info "Configuring Wi-Fi..."
        prompt WIFI_SSID "  Wi-Fi network name (SSID)"
        prompt_secret WIFI_PASS "  Wi-Fi password"
        echo

        # Detect network manager
        if command -v nmcli >/dev/null 2>&1; then
            info "Using NetworkManager to connect..."
            nmcli device wifi connect "$WIFI_SSID" password "$WIFI_PASS" 2>/dev/null && {
                ok "Connected to Wi-Fi: ${WIFI_SSID}"
                WIFI_CONFIGURED=true
            } || warn "nmcli connection failed — will configure wpa_supplicant instead"
        fi

        if [ "$WIFI_CONFIGURED" = false ]; then
            WPA_CONF="/etc/wpa_supplicant/wpa_supplicant.conf"
            info "Writing wpa_supplicant config..."

            # Backup existing config
            [ -f "$WPA_CONF" ] && cp "$WPA_CONF" "${WPA_CONF}.bak.$(date +%s)"

            cat > "$WPA_CONF" <<WPAEOF
ctrl_interface=DIR=/var/run/wpa_supplicant GROUP=netdev
update_config=1
country=DK

network={
    ssid="${WIFI_SSID}"
    psk="${WIFI_PASS}"
    key_mgmt=WPA-PSK
}
WPAEOF
            chmod 600 "$WPA_CONF"

            # Enable and restart wpa_supplicant for wlan0
            if systemctl is-active --quiet wpa_supplicant 2>/dev/null; then
                systemctl restart wpa_supplicant
            fi

            # Also set up dhcpcd or systemd-networkd
            if command -v dhcpcd >/dev/null 2>&1; then
                systemctl restart dhcpcd 2>/dev/null || true
            fi

            # Bring up interface
            ip link set wlan0 up 2>/dev/null || true
            wpa_cli -i wlan0 reconfigure 2>/dev/null || true

            # Wait for connection
            info "Waiting for Wi-Fi connection (up to 30s)..."
            for i in $(seq 1 15); do
                if ip route | grep -q default; then
                    ok "Connected to Wi-Fi: ${WIFI_SSID}"
                    WIFI_CONFIGURED=true
                    break
                fi
                sleep 2
            done

            if [ "$WIFI_CONFIGURED" = false ]; then
                warn "Wi-Fi connection not confirmed yet. It may connect after reboot."
                warn "Config written to ${WPA_CONF} — it will persist across reboots."
            fi
        fi
        ;;
    *)
        info "Using Ethernet — checking connectivity..."
        if ip route | grep -q default; then
            ok "Network is connected"
        else
            warn "No default route detected. Ensure Ethernet cable is plugged in."
        fi
        ;;
esac

# ── Optional: Serial port config ────────────────────────────
echo
echo -e "${BOLD}  3d. Serial Port (RS485 adapter)${NC}"
echo

# List available serial ports
AVAILABLE_PORTS=$(ls /dev/ttyUSB* /dev/ttyACM* /dev/ttyAMA* /dev/ttyS* 2>/dev/null | head -10 || true)
if [ -n "$AVAILABLE_PORTS" ]; then
    info "Detected serial ports:"
    echo "$AVAILABLE_PORTS" | while read -r port; do echo "    $port"; done
    echo
fi

prompt SERIAL_PORT "  Serial port" "/dev/ttyUSB0"
prompt BAUD_RATE "  Baud rate" "9600"
prompt READING_INTERVAL "  Reading interval (seconds)" "5"
ok "Serial: ${SERIAL_PORT} @ ${BAUD_RATE} baud, every ${READING_INTERVAL}s"

# ══════════════════════════════════════════════════════════════
# Step 4: Write config, create service, verify
# ══════════════════════════════════════════════════════════════
echo
echo -e "${BOLD}── Step 4/4: Finalize Installation ──${NC}"

# ── Write secure config file ────────────────────────────────
info "Writing configuration to ${CONFIG_FILE}..."
mkdir -p "$CONFIG_DIR"

cat > "$CONFIG_FILE" <<CFGEOF
# ═══════════════════════════════════════════════════
# IoT Device — Configuration
# Generated by installer on $(date -Iseconds)
# ═══════════════════════════════════════════════════

# Device identity
DEVICE_ID=${DEVICE_ID}
DEVICE_DESCRIPTION=${DEVICE_DESCRIPTION:-}

# API connection
API_BASE_URL=${API_URL}
API_KEY=${API_KEY}

# Serial port
SERIAL_PORT=${SERIAL_PORT}
SERIAL_BAUD_RATE=${BAUD_RATE}
READING_INTERVAL=${READING_INTERVAL}

# Logging
RUST_LOG=info
CFGEOF

# Secure the config file (readable only by root)
chown root:root "$CONFIG_FILE"
chmod 600 "$CONFIG_FILE"
ok "Config written: ${CONFIG_FILE} (mode 600, root-only)"

# ── Create log directory ─────────────────────────────────────
mkdir -p "$LOG_DIR"
ok "Log directory: ${LOG_DIR}"

# ── Create systemd service ───────────────────────────────────
info "Creating systemd service: ${SERVICE_NAME}..."

cat > "$SERVICE_FILE" <<SVCEOF
[Unit]
Description=IoT Electricity Meter Reader (${DEVICE_ID})
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=300
StartLimitBurst=5

[Service]
Type=simple
EnvironmentFile=${CONFIG_FILE}
ExecStart=${INSTALL_DIR}/${BINARY_NAME}
WorkingDirectory=${INSTALL_DIR}
Restart=always
RestartSec=10

# Security hardening
User=root
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=${LOG_DIR}
PrivateTmp=true

# Logging
StandardOutput=journal
StandardError=journal
SyslogIdentifier=${SERVICE_NAME}

[Install]
WantedBy=multi-user.target
SVCEOF

systemctl daemon-reload
systemctl enable "$SERVICE_NAME"
ok "Systemd service created and enabled"

# ── Verify installation ─────────────────────────────────────
echo
echo -e "${BOLD}── Installation Summary ──${NC}"
echo
echo "  Binary:       ${INSTALL_DIR}/${BINARY_NAME}"
echo "  Config:       ${CONFIG_FILE} (mode 600)"
echo "  Service:      ${SERVICE_NAME}.service (enabled)"
echo "  Logs:         journalctl -u ${SERVICE_NAME} -f"
echo "  Device ID:    ${DEVICE_ID}"
echo "  API URL:      ${API_URL}"
echo "  Serial Port:  ${SERIAL_PORT} @ ${BAUD_RATE} baud"
[ -n "${DEVICE_DESCRIPTION:-}" ] && echo "  Description:  ${DEVICE_DESCRIPTION}"
echo

# ── Test connectivity ─────────────────────────────────────────
info "Testing connection to API server..."
HTTP_CODE=$(curl -sk -o /dev/null -w "%{http_code}" "${API_URL}/v1/health" 2>/dev/null || echo "000")
if [ "$HTTP_CODE" = "200" ]; then
    ok "API server is reachable (HTTP ${HTTP_CODE})"
elif [ "$HTTP_CODE" = "000" ]; then
    warn "Cannot reach API server at ${API_URL}. Check network/URL."
    warn "The service will retry automatically when started."
else
    warn "API server responded with HTTP ${HTTP_CODE} (expected 200)"
fi

# ── Start service ────────────────────────────────────────────
echo
if confirm "Start the IoT device service now?"; then
    systemctl start "$SERVICE_NAME"
    sleep 2
    if systemctl is-active --quiet "$SERVICE_NAME"; then
        ok "Service is running!"
        echo "  View logs:  journalctl -u ${SERVICE_NAME} -f"
    else
        warn "Service failed to start. Check logs:"
        echo "  journalctl -u ${SERVICE_NAME} --no-pager -n 20"
    fi
else
    info "Service not started. Start manually with:"
    echo "  sudo systemctl start ${SERVICE_NAME}"
fi

# ── Self-delete installer ────────────────────────────────────
echo
if [ -n "$SELF_PATH" ] && [ -f "$SELF_PATH" ]; then
    if confirm "Delete this installer script?"; then
        rm -f "$SELF_PATH"
        ok "Installer removed: ${SELF_PATH}"
    else
        info "Installer kept at: ${SELF_PATH}"
    fi
else
    info "Installer was piped — nothing to clean up."
fi

echo
echo -e "${GREEN}${BOLD}✓ Installation complete!${NC}"
echo
echo "  Useful commands:"
echo "    sudo systemctl status ${SERVICE_NAME}    # Check status"
echo "    sudo systemctl restart ${SERVICE_NAME}   # Restart"
echo "    sudo systemctl stop ${SERVICE_NAME}      # Stop"
echo "    journalctl -u ${SERVICE_NAME} -f         # Live logs"
echo "    sudo cat ${CONFIG_FILE}                  # View config"
echo
