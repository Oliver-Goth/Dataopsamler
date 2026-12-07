#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════
# IoT Electricity Reader — Device Installer
# ═══════════════════════════════════════════════════════════════
# Public installer for Raspberry Pi.
#
# Registration-code provisioning flow:
#   1. User downloads & runs this installer on the Pi (public, no auth)
#   2. Installer prompts: device name, description, network, registration code
#   3. User gets the registration code from the frontend dashboard
#      ("Add Device" → generates temp code like ABCD-1234-EFGH, valid 10 min)
#   4. Installer POSTs to /api/v1/devices/register with code + device name
#   5. Backend verifies code, returns device_id + device_secret
#   6. Installer stores credentials in /etc/iot-device/device.json (chmod 600)
#   7. Runtime binary downloaded, systemd service created, device starts
#
# Usage:
#   curl --proto '=https' --proto-redir '=https' -fsSL -o install.sh https://your-domain.example/downloads/install.sh
#   chmod +x install.sh && sudo ./install.sh
#   — or —
#   chmod +x install.sh && sudo ./install.sh
# ═══════════════════════════════════════════════════════════════

set -eo pipefail

# ── Constants ─────────────────────────────────────────────────
REPO="Oliver-Goth/Dataopsamler"
BINARY_NAME="electricity_reader"
CONFIG_DIR="/etc/iot-device"
CREDENTIALS_FILE="${CONFIG_DIR}/device.json"
CONFIG_FILE="${CONFIG_DIR}/config.env"
DEFAULT_INSTALL_DIR="/opt/iot-device"
SERVICE_NAME="iot-device"
SERVICE_FILE="/etc/systemd/system/${SERVICE_NAME}.service"
# BASH_SOURCE is unset when piped via stdin — disable nounset briefly
set +u
SELF_PATH="$(realpath "${BASH_SOURCE[0]:-}" 2>/dev/null || echo "")"
set -u

# ── Colors ────────────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# ── Helpers ───────────────────────────────────────────────────
info()  { echo -e "${CYAN}[INFO]${NC}  $*"; }
ok()    { echo -e "${GREEN}[ OK ]${NC}  $*"; }
warn()  { echo -e "${YELLOW}[WARN]${NC}  $*"; }
fail()  { echo -e "${RED}[FAIL]${NC}  $*"; exit 1; }

prompt() {
    local var_name="$1" prompt_text="$2" default="${3:-}"
    if [ -n "$default" ]; then
        read -rp "$(echo -e "${BOLD}${prompt_text}${NC} [${default}]: ")" value
        printf -v "$var_name" '%s' "${value:-$default}"
    else
        read -rp "$(echo -e "${BOLD}${prompt_text}${NC}: ")" value
        printf -v "$var_name" '%s' "$value"
    fi
}

prompt_secret() {
    local var_name="$1" prompt_text="$2"
    read -srp "$(echo -e "${BOLD}${prompt_text}${NC}: ")" value
    echo ""
    printf -v "$var_name" '%s' "$value"
}

confirm() {
    local prompt_text="$1"
    read -rp "$(echo -e "${BOLD}${prompt_text}${NC} [Y/n]: ")" yn
    case "$yn" in
        [Nn]*) return 1 ;;
        *) return 0 ;;
    esac
}

# ══════════════════════════════════════════════════════════════
# Step 0: Pre-flight checks
# ══════════════════════════════════════════════════════════════
preflight() {
    echo ""
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  IoT Electricity Reader — Installer${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo ""

    if [ "$(id -u)" -ne 0 ]; then
        fail "This installer must be run as root (use sudo)."
    fi

    for cmd in curl jq systemctl; do
        if ! command -v "$cmd" &>/dev/null; then
            info "Installing missing dependency: $cmd"
            apt-get update -qq && apt-get install -y -qq "$cmd" >/dev/null 2>&1 \
                || fail "Could not install $cmd. Install it manually and re-run."
        fi
    done

    ARCH="$(uname -m)"
    if [[ "$ARCH" != "aarch64" && "$ARCH" != "arm64" ]]; then
        warn "This installer is designed for ARM64 (Raspberry Pi)."
        warn "Detected architecture: $ARCH"
        confirm "Continue anyway?" || exit 0
    fi

    ok "Pre-flight checks passed"
}

# ══════════════════════════════════════════════════════════════
# Step 1: Gather device info and registration code
# ══════════════════════════════════════════════════════════════
gather_info() {
    echo ""
    echo -e "${BOLD}── Step 1/6: Device Information ──${NC}"
    echo ""

    prompt API_URL "  Backend API URL" "https://your-server.com"
    API_URL="${API_URL%/}"  # strip trailing slash
    [[ "$API_URL" == https://* ]] || fail "Backend API URL must use HTTPS."

    echo ""
    echo -e "  ${CYAN}Device Identity${NC}"
    prompt DEVICE_NAME "    Device name" "device-001"
    prompt DEVICE_DESC "    Description (optional, Enter to skip)" ""

    echo ""
    echo -e "  ${CYAN}Registration Code${NC}"
    echo "    Get this from the dashboard: Devices → Add Device → copy code"
    echo "    Format: XXXX-XXXX-XXXX (valid for 10 minutes)"
    echo ""
    prompt REG_CODE "    Registration code" ""

    if [ -z "$REG_CODE" ]; then
        fail "Registration code is required."
    fi
}

# ══════════════════════════════════════════════════════════════
# Step 2: Network configuration
# ══════════════════════════════════════════════════════════════
setup_network() {
    echo ""
    echo -e "${BOLD}── Step 2/6: Network Connection ──${NC}"
    echo ""
    echo "    a) WiFi"
    echo "    b) Ethernet (already connected)"
    echo ""
    prompt NET_CHOICE "    Choice" "b"

    case "$NET_CHOICE" in
        [Aa]|wifi|WiFi) setup_wifi ;;
        *)
            info "    Using existing Ethernet connection."
            if ping -c 1 -W 3 8.8.8.8 &>/dev/null; then
                ok "    Network connectivity confirmed."
            else
                warn "    No internet detected — check your cable."
            fi
            ;;
    esac
}

# ── WiFi helper ───────────────────────────────────────────────
setup_wifi() {
    echo ""
    if command -v nmcli &>/dev/null; then
        info "    Available WiFi networks:"
        nmcli device wifi list 2>/dev/null | head -15 || true
        echo ""
        prompt WIFI_SSID "    WiFi SSID" ""
        prompt_secret WIFI_PASS "    WiFi password"
        info "    Connecting..."
        if nmcli device wifi connect "$WIFI_SSID" password "$WIFI_PASS" 2>/dev/null; then
            ok "    Connected to $WIFI_SSID"
        else
            warn "    WiFi connection failed. Configure manually."
        fi
    elif [ -f /etc/wpa_supplicant/wpa_supplicant.conf ]; then
        prompt WIFI_SSID "    WiFi SSID" ""
        prompt_secret WIFI_PASS "    WiFi password"
        prompt WIFI_COUNTRY "    Country code" "DK"
        local wpa_conf="/etc/wpa_supplicant/wpa_supplicant.conf"
        cp "$wpa_conf" "${wpa_conf}.bak.$(date +%s)" 2>/dev/null || true
        cat > "$wpa_conf" <<WPAEOF
ctrl_interface=DIR=/var/run/wpa_supplicant GROUP=netdev
update_config=1
country=${WIFI_COUNTRY}

network={
    ssid="${WIFI_SSID}"
    psk="${WIFI_PASS}"
    key_mgmt=WPA-PSK
}
WPAEOF
        chmod 600 "$wpa_conf"
        wpa_cli -i wlan0 reconfigure 2>/dev/null || true
        sleep 5
        if ping -c 1 -W 5 8.8.8.8 &>/dev/null; then
            ok "    Connected to $WIFI_SSID"
        else
            warn "    WiFi may not be connected yet."
        fi
    else
        warn "    No WiFi manager found. Configure manually."
    fi
}

# ══════════════════════════════════════════════════════════════
# Step 3: Register device with the backend
# ══════════════════════════════════════════════════════════════
register_device() {
    echo ""
    echo -e "${BOLD}── Step 3/6: Register Device ──${NC}"
    info "  Sending registration code to backend..."

    local response http_code body
    response=$(curl --proto '=https' -sS -w "\n%{http_code}" \
        -X POST "${API_URL}/api/v1/devices/register" \
        -H "Content-Type: application/json" \
        -d "{\"registration_code\":\"${REG_CODE}\",\"device_name\":\"${DEVICE_NAME}\",\"device_description\":\"${DEVICE_DESC}\"}" \
        --connect-timeout 10 \
        --max-time 15 \
        2>&1) || true

    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')

    if [ "$http_code" != "200" ]; then
        local detail
        detail=$(echo "$body" | jq -r '.detail // empty' 2>/dev/null || echo "")
        case "$http_code" in
            400)
                fail "  Registration failed: ${detail:-Invalid or expired code.}"
                ;;
            000)
                fail "  Could not reach server at ${API_URL}. Check the URL, network, and certificate settings."
                ;;
            *)
                fail "  Registration failed (HTTP ${http_code}): ${detail:-unknown error}"
                ;;
        esac
    fi

    DEVICE_ID=$(echo "$body" | jq -r '.device_id // empty')
    DEVICE_SECRET=$(echo "$body" | jq -r '.device_secret // empty')

    if [ -z "$DEVICE_ID" ] || [ -z "$DEVICE_SECRET" ]; then
        fail "  Server response missing device credentials. Raw response:\n  $body"
    fi

    ok "  Device registered!"
    info "  Device ID: ${DEVICE_ID}"
}

# ══════════════════════════════════════════════════════════════
# Step 4: Store credentials securely
# ══════════════════════════════════════════════════════════════
store_credentials() {
    echo ""
    echo -e "${BOLD}── Step 4/6: Store Credentials ──${NC}"

    mkdir -p "$CONFIG_DIR"

    cat > "$CREDENTIALS_FILE" <<JSONEOF
{
  "device_id": "${DEVICE_ID}",
  "device_secret": "${DEVICE_SECRET}",
  "device_name": "${DEVICE_NAME}",
  "api_url": "${API_URL}",
  "registered_at": "$(date -Iseconds)"
}
JSONEOF

    chown root:root "$CREDENTIALS_FILE"
    chmod 600 "$CREDENTIALS_FILE"
    ok "  Credentials saved: ${CREDENTIALS_FILE} (chmod 600)"
}

# ══════════════════════════════════════════════════════════════
# Step 5: Download binary + configure serial
# ══════════════════════════════════════════════════════════════
download_and_configure() {
    echo ""
    echo -e "${BOLD}── Step 5/6: Download & Configure ──${NC}"

    # Install directory
    prompt INSTALL_DIR "  Install directory" "$DEFAULT_INSTALL_DIR"
    INSTALL_DIR="$(eval echo "$INSTALL_DIR")"
    mkdir -p "$INSTALL_DIR"

    # Download binary. By default this is served by the deployed gateway so
    # private GitHub releases are not required on the Raspberry Pi.
    local download_base_url="${DOWNLOAD_BASE_URL:-${API_URL}/downloads}"
    download_base_url="${download_base_url%/}"
    local download_url="${download_base_url}/${BINARY_NAME}"
    local binary_path="${INSTALL_DIR}/${BINARY_NAME}"
    local tmp_binary_path="${INSTALL_DIR}/.${BINARY_NAME}.download"
    info "  Downloading latest release..."

    if systemctl is-active --quiet "$SERVICE_NAME" 2>/dev/null; then
        info "  Stopping existing ${SERVICE_NAME} service before updating binary..."
        systemctl stop "$SERVICE_NAME"
    fi

    rm -f "$tmp_binary_path"
    if curl -fkSL -o "$tmp_binary_path" "$download_url"; then
        chmod +x "$tmp_binary_path"
        mv -f "$tmp_binary_path" "$binary_path"
        ok "  Binary installed: ${binary_path}"
    else
        rm -f "$tmp_binary_path"
        fail "  Download failed. Expected binary at:\n  ${download_url}"
    fi

    # Serial port configuration
    echo ""
    echo -e "  ${CYAN}Serial Port (RS485 Adapter)${NC}"

    local usb_ports
    usb_ports=$(ls /dev/ttyUSB* /dev/ttyACM* 2>/dev/null || true)

    if [ -n "$usb_ports" ]; then
        info "    Detected serial ports:"
        for p in $usb_ports; do
            echo "      - $p"
        done
        echo "    Enter 'auto' to let the service pick the connected USB adapter at startup."
        prompt SERIAL_PORT "    Serial port" "auto"
    else
        warn "    No USB serial ports detected."
        prompt SERIAL_PORT "    Serial port (e.g. /dev/ttyUSB0, or auto)" "auto"
    fi

    if [ "$SERIAL_PORT" = "auto" ] || [ "$SERIAL_PORT" = "AUTO" ]; then
        SERIAL_PORT=""
    fi

    prompt BAUD_RATE "    Baud rate" "9600"
    prompt READING_INTERVAL "    Reading interval (seconds)" "5"

    # Write config file (non-secret runtime settings)
    cat > "$CONFIG_FILE" <<ENVEOF
# IoT Device Configuration — generated $(date -Iseconds)

# Device
DEVICE_ID=${DEVICE_ID}
DEVICE_NAME=${DEVICE_NAME}
DEVICE_DESCRIPTION=${DEVICE_DESC:-}

# Backend API
API_BASE_URL=${API_URL}

# Credentials file (contains device_secret)
DEVICE_CREDENTIALS=${CREDENTIALS_FILE}

# Serial / MODBUS
SERIAL_PORT=${SERIAL_PORT:-}
SERIAL_BAUD_RATE=${BAUD_RATE}
READING_INTERVAL=${READING_INTERVAL}

# Logging
RUST_LOG=info
ENVEOF

    chown root:root "$CONFIG_FILE"
    chmod 644 "$CONFIG_FILE"
    ok "  Config: $CONFIG_FILE"
}

# ══════════════════════════════════════════════════════════════
# Step 6: Create systemd service and start
# ══════════════════════════════════════════════════════════════
finalize() {
    echo ""
    echo -e "${BOLD}── Step 6/6: Create Service ──${NC}"

    cat > "$SERVICE_FILE" <<SVCEOF
[Unit]
Description=IoT Electricity Reader (${DEVICE_NAME})
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=300
StartLimitBurst=5

[Service]
Type=simple
EnvironmentFile=${CONFIG_FILE}
ExecStart=${INSTALL_DIR}/${BINARY_NAME}
WorkingDirectory=${INSTALL_DIR}
Restart=on-failure
RestartSec=10
StandardOutput=journal
StandardError=journal
SyslogIdentifier=${SERVICE_NAME}

# Security hardening
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=${INSTALL_DIR}
ReadOnlyPaths=${CONFIG_DIR}
PrivateTmp=true

[Install]
WantedBy=multi-user.target
SVCEOF

    systemctl daemon-reload
    systemctl enable "$SERVICE_NAME"
    ok "  Service: ${SERVICE_NAME}.service (enabled, starts on boot)"
}

# ══════════════════════════════════════════════════════════════
# Summary & launch
# ══════════════════════════════════════════════════════════════
finish() {
    echo ""
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  Installation Complete${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "  Binary:        ${GREEN}${INSTALL_DIR}/${BINARY_NAME}${NC}"
    echo -e "  Credentials:   ${GREEN}${CREDENTIALS_FILE}${NC}"
    echo -e "  Config:        ${GREEN}${CONFIG_FILE}${NC}"
    echo -e "  Service:       ${GREEN}${SERVICE_NAME}.service${NC}"
    echo ""
    echo -e "  Device ID:     ${CYAN}${DEVICE_ID}${NC}"
    echo -e "  Device Name:   ${CYAN}${DEVICE_NAME}${NC}"
    echo -e "  API URL:       ${CYAN}${API_URL}${NC}"
    echo -e "  Serial:        ${CYAN}${SERIAL_PORT:-auto-detect}${NC}"
    echo -e "  Interval:      ${CYAN}${READING_INTERVAL}s${NC}"
    echo ""

    if confirm "  Start the service now?"; then
        systemctl start "$SERVICE_NAME"
        sleep 2
        if systemctl is-active --quiet "$SERVICE_NAME"; then
            ok "  Service is running!"
        else
            warn "  Service failed to start. Check: journalctl -u $SERVICE_NAME -n 20"
        fi
    else
        info "  Start later: sudo systemctl start $SERVICE_NAME"
    fi

    # Self-delete offer
    if [ -n "$SELF_PATH" ] && [ -f "$SELF_PATH" ]; then
        if confirm "  Delete this installer script?"; then
            rm -f "$SELF_PATH"
            ok "  Installer deleted."
        fi
    fi

    echo ""
    echo -e "${BOLD}Useful commands:${NC}"
    echo "  sudo systemctl status $SERVICE_NAME      # Status"
    echo "  sudo journalctl -u $SERVICE_NAME -f      # Follow logs"
    echo "  sudo systemctl restart $SERVICE_NAME     # Restart"
    echo "  sudo nano $CONFIG_FILE                   # Edit config"
    echo "  sudo cat $CREDENTIALS_FILE               # View credentials"
    echo "  sudo ./install.sh --uninstall            # Remove everything"
    echo ""
    ok "Done."
}

# ── Uninstall ─────────────────────────────────────────────────
uninstall() {
    echo -e "${BOLD}Uninstalling IoT Device...${NC}"
    systemctl stop "$SERVICE_NAME" 2>/dev/null || true
    systemctl disable "$SERVICE_NAME" 2>/dev/null || true
    rm -f "$SERVICE_FILE"
    systemctl daemon-reload
    confirm "Remove binary at ${DEFAULT_INSTALL_DIR}?" && rm -rf "$DEFAULT_INSTALL_DIR" && ok "Binary removed."
    confirm "Remove config + credentials at ${CONFIG_DIR}?" && rm -rf "$CONFIG_DIR" && ok "Config + credentials removed."
    ok "Uninstall complete."
    exit 0
}

# ══════════════════════════════════════════════════════════════
# Main
# ══════════════════════════════════════════════════════════════
main() {
    case "${1:-}" in
        --uninstall) uninstall ;;
        --help|-h)
            echo "Usage: sudo ./install.sh [--uninstall]"
            exit 0
            ;;
    esac

    preflight              # 0. Root, deps, arch check
    gather_info            # 1. Device name, description, registration code
    setup_network          # 2. WiFi or Ethernet
    register_device        # 3. POST code to backend, get device_id + secret
    store_credentials      # 4. Save device.json (chmod 600)
    download_and_configure # 5. Download binary, serial port, config.env
    finalize               # 6. Create systemd service
    finish                 # Summary, start, cleanup
}

main "$@"
