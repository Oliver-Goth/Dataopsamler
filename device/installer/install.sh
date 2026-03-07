#!/usr/bin/env bash
# ═══════════════════════════════════════════════════════════════
# IoT Electricity Reader — Device Installer
# ═══════════════════════════════════════════════════════════════
# Minimal terminal installer for Raspberry Pi.
# Downloads the binary, runs interactive setup, stores config
# securely, creates a systemd service, then self-deletes.
#
# Usage:
#   curl -sSL https://raw.githubusercontent.com/Oliver-Goth/Dataopsamler/main/device/installer/install.sh | sudo bash
#   — or —
#   chmod +x install.sh && sudo ./install.sh
# ═══════════════════════════════════════════════════════════════

set -euo pipefail

# ── Constants ─────────────────────────────────────────────────
REPO="Oliver-Goth/Dataopsamler"
ARTIFACT_NAME="device-arm64"
BINARY_NAME="electricity_reader"
CONFIG_DIR="/etc/iot-device"
CONFIG_FILE="${CONFIG_DIR}/config.env"
DEFAULT_INSTALL_DIR="/opt/iot-device"
SERVICE_NAME="iot-device"
SERVICE_FILE="/etc/systemd/system/${SERVICE_NAME}.service"
GITHUB_API="https://api.github.com"
SELF_PATH="$(realpath "${BASH_SOURCE[0]:-}" 2>/dev/null || echo "")"

# ── Colors (minimal) ─────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# ── Helpers ───────────────────────────────────────────────────
info()  { echo -e "${CYAN}[INFO]${NC}  $*"; }
ok()    { echo -e "${GREEN}[OK]${NC}    $*"; }
warn()  { echo -e "${YELLOW}[WARN]${NC}  $*"; }
fail()  { echo -e "${RED}[ERROR]${NC} $*"; exit 1; }

prompt() {
    local var_name="$1" prompt_text="$2" default="${3:-}"
    if [ -n "$default" ]; then
        read -rp "$(echo -e "${BOLD}${prompt_text}${NC} [${default}]: ")" value
        eval "$var_name=\"${value:-$default}\""
    else
        read -rp "$(echo -e "${BOLD}${prompt_text}${NC}: ")" value
        eval "$var_name=\"$value\""
    fi
}

prompt_secret() {
    local var_name="$1" prompt_text="$2"
    read -srp "$(echo -e "${BOLD}${prompt_text}${NC}: ")" value
    echo ""
    eval "$var_name=\"$value\""
}

confirm() {
    local prompt_text="$1"
    read -rp "$(echo -e "${BOLD}${prompt_text}${NC} [Y/n]: ")" yn
    case "$yn" in
        [Nn]*) return 1 ;;
        *) return 0 ;;
    esac
}

# ── Pre-flight checks ────────────────────────────────────────
preflight() {
    echo ""
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  IoT Electricity Reader — Installer${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo ""

    # Must be root
    if [ "$(id -u)" -ne 0 ]; then
        fail "This installer must be run as root (use sudo)."
    fi

    # Check required tools
    for cmd in curl jq unzip systemctl; do
        if ! command -v "$cmd" &>/dev/null; then
            info "Installing missing dependency: $cmd"
            apt-get update -qq && apt-get install -y -qq "$cmd" >/dev/null 2>&1 \
                || fail "Could not install $cmd. Install it manually and re-run."
        fi
    done

    # Check architecture
    ARCH="$(uname -m)"
    if [[ "$ARCH" != "aarch64" && "$ARCH" != "arm64" ]]; then
        warn "This installer is designed for ARM64 (Raspberry Pi)."
        warn "Detected architecture: $ARCH"
        confirm "Continue anyway?" || exit 0
    fi

    ok "Pre-flight checks passed"
}

# ── Step 1: Choose install location ──────────────────────────
choose_install_dir() {
    echo ""
    echo -e "${BOLD}── Step 1/4: Install Location ──${NC}"
    prompt INSTALL_DIR "Where should the program be installed?" "$DEFAULT_INSTALL_DIR"

    # Expand and create
    INSTALL_DIR="$(eval echo "$INSTALL_DIR")"
    mkdir -p "$INSTALL_DIR"
    ok "Install directory: $INSTALL_DIR"
}

# ── Step 2: Download binary ──────────────────────────────────
download_binary() {
    echo ""
    echo -e "${BOLD}── Downloading latest device binary ──${NC}"

    # Try gh CLI first (if user is authenticated)
    if command -v gh &>/dev/null; then
        info "Using GitHub CLI to download artifact..."
        if gh run download --repo "$REPO" --name "$ARTIFACT_NAME" --dir "$INSTALL_DIR" 2>/dev/null; then
            chmod +x "${INSTALL_DIR}/${BINARY_NAME}"
            ok "Binary downloaded via gh CLI"
            return 0
        fi
        warn "gh CLI download failed, falling back to API..."
    fi

    # Fallback: GitHub API (requires a token for private repos)
    info "Fetching latest successful workflow run..."

    local token=""
    if [ -n "${GITHUB_TOKEN:-}" ]; then
        token="$GITHUB_TOKEN"
    else
        warn "No GITHUB_TOKEN set. If the repo is private, the download will fail."
        prompt token "GitHub Personal Access Token (leave empty for public repo)" ""
    fi

    local auth_header=""
    if [ -n "$token" ]; then
        auth_header="Authorization: Bearer $token"
    fi

    # Get latest successful run on main
    local runs_url="${GITHUB_API}/repos/${REPO}/actions/runs?branch=main&status=success&per_page=5"
    local run_id
    run_id=$(curl -sS ${auth_header:+-H "$auth_header"} "$runs_url" \
        | jq -r '.workflow_runs[0].id // empty')

    if [ -z "$run_id" ]; then
        fail "No successful CI runs found on main. Push to main first to trigger the build."
    fi

    info "Latest run ID: $run_id"

    # Get artifact download URL
    local artifacts_url="${GITHUB_API}/repos/${REPO}/actions/runs/${run_id}/artifacts"
    local download_url
    download_url=$(curl -sS ${auth_header:+-H "$auth_header"} "$artifacts_url" \
        | jq -r ".artifacts[] | select(.name == \"${ARTIFACT_NAME}\") | .archive_download_url // empty")

    if [ -z "$download_url" ]; then
        fail "Artifact '${ARTIFACT_NAME}' not found in run $run_id."
    fi

    # Download and extract
    local tmp_zip="/tmp/${ARTIFACT_NAME}.zip"
    info "Downloading artifact..."
    curl -sS -L ${auth_header:+-H "$auth_header"} -o "$tmp_zip" "$download_url" \
        || fail "Download failed."

    unzip -o -q "$tmp_zip" -d "$INSTALL_DIR" \
        || fail "Failed to extract artifact."
    rm -f "$tmp_zip"

    chmod +x "${INSTALL_DIR}/${BINARY_NAME}"
    ok "Binary installed: ${INSTALL_DIR}/${BINARY_NAME}"
}

# ── Step 3: Device setup wizard ──────────────────────────────
setup_device() {
    echo ""
    echo -e "${BOLD}── Step 2/4: Device Configuration ──${NC}"
    echo ""

    # 1. Device identity
    echo -e "${CYAN}1. Device Identity${NC}"
    prompt DEVICE_ID "   Device name (unique ID)" "device-001"
    prompt DEVICE_DESC "   Device description (optional, press Enter to skip)" ""
    echo ""

    # 2. Authentication
    echo -e "${CYAN}2. Backend Authentication${NC}"
    prompt API_URL "   Backend API URL" "https://api.example.com/api"
    prompt_secret API_KEY "   API Key (shared secret from the server's .env)"
    while [ -z "$API_KEY" ]; do
        warn "   API key cannot be empty."
        prompt_secret API_KEY "   API Key"
    done
    echo ""

    # 3. Network configuration
    echo -e "${CYAN}3. Network Connection${NC}"
    echo "   How should this device connect to the network?"
    echo ""
    echo "     a) WiFi    — connect to a wireless network"
    echo "     b) Ethernet — already connected via cable (no setup needed)"
    echo ""
    prompt NET_CHOICE "   Choice" "b"

    case "$NET_CHOICE" in
        [Aa]|wifi|WiFi)
            setup_wifi
            ;;
        *)
            info "   Using existing Ethernet connection."
            # Verify connectivity
            if ping -c 1 -W 3 8.8.8.8 &>/dev/null; then
                ok "   Network connectivity confirmed."
            else
                warn "   No internet connectivity detected. Check cable."
            fi
            ;;
    esac

    # 4. Serial port (auto-detect or manual)
    echo ""
    echo -e "${CYAN}4. Serial Port (RS485 Adapter)${NC}"

    # Try to auto-detect USB serial adapters
    local detected_ports=""
    if [ -d /dev/serial/by-id ]; then
        detected_ports=$(ls /dev/serial/by-id/ 2>/dev/null || true)
    fi
    local usb_ports
    usb_ports=$(ls /dev/ttyUSB* /dev/ttyACM* 2>/dev/null || true)

    if [ -n "$usb_ports" ]; then
        info "   Detected serial ports:"
        for p in $usb_ports; do
            echo "     - $p"
        done
        local first_port
        first_port=$(echo "$usb_ports" | head -n1)
        prompt SERIAL_PORT "   Serial port" "$first_port"
    else
        warn "   No USB serial ports detected."
        prompt SERIAL_PORT "   Serial port (e.g., /dev/ttyUSB0, leave empty to auto-detect)" ""
    fi

    prompt BAUD_RATE "   Baud rate" "9600"
    prompt READING_INTERVAL "   Reading interval (seconds)" "5"
}

# ── WiFi Setup ────────────────────────────────────────────────
setup_wifi() {
    echo ""
    info "   Setting up WiFi connection..."

    # Check if NetworkManager or wpa_supplicant is available
    if command -v nmcli &>/dev/null; then
        # NetworkManager path
        echo ""
        info "   Available WiFi networks:"
        nmcli device wifi list 2>/dev/null | head -20 || true
        echo ""
        prompt WIFI_SSID "   WiFi SSID (network name)" ""
        prompt_secret WIFI_PASS "   WiFi password"

        info "   Connecting to '$WIFI_SSID'..."
        if nmcli device wifi connect "$WIFI_SSID" password "$WIFI_PASS" 2>/dev/null; then
            ok "   Connected to WiFi: $WIFI_SSID"
        else
            warn "   WiFi connection failed. You may need to configure manually."
        fi

    elif [ -f /etc/wpa_supplicant/wpa_supplicant.conf ]; then
        # wpa_supplicant path (Raspberry Pi OS legacy)
        prompt WIFI_SSID "   WiFi SSID (network name)" ""
        prompt_secret WIFI_PASS "   WiFi password"
        prompt WIFI_COUNTRY "   WiFi country code" "DK"

        local wpa_conf="/etc/wpa_supplicant/wpa_supplicant.conf"

        # Backup existing config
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

        info "   Restarting WiFi interface..."
        wpa_cli -i wlan0 reconfigure 2>/dev/null || true
        sleep 5

        if ping -c 1 -W 5 8.8.8.8 &>/dev/null; then
            ok "   Connected to WiFi: $WIFI_SSID"
        else
            warn "   WiFi may not be connected yet. Check credentials."
        fi
    else
        warn "   No supported WiFi manager found (nmcli / wpa_supplicant)."
        warn "   Please configure WiFi manually before running the device."
    fi
}

# ── Step 4: Write secure config ──────────────────────────────
write_config() {
    echo ""
    echo -e "${BOLD}── Step 3/4: Writing Secure Configuration ──${NC}"

    mkdir -p "$CONFIG_DIR"

    cat > "$CONFIG_FILE" <<ENVEOF
# ═══════════════════════════════════════════════════
# IoT Device Configuration
# Generated by installer on $(date -Iseconds)
# ═══════════════════════════════════════════════════

# Device Identity
DEVICE_ID=${DEVICE_ID}
DEVICE_DESCRIPTION=${DEVICE_DESC:-}

# Backend API
API_BASE_URL=${API_URL}
API_KEY=${API_KEY}

# Serial / MODBUS
SERIAL_PORT=${SERIAL_PORT:-}
SERIAL_BAUD_RATE=${BAUD_RATE}
READING_INTERVAL=${READING_INTERVAL}

# Logging
RUST_LOG=info
ENVEOF

    # Lock down permissions: root-only read
    chown root:root "$CONFIG_FILE"
    chmod 600 "$CONFIG_FILE"

    ok "Config written: $CONFIG_FILE (mode 600, root only)"
}

# ── Step 5: Create systemd service ───────────────────────────
create_service() {
    echo ""
    echo -e "${BOLD}── Step 4/4: Creating System Service ──${NC}"

    cat > "$SERVICE_FILE" <<SVCEOF
[Unit]
Description=IoT Electricity Reader (${DEVICE_ID})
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
PrivateTmp=true

[Install]
WantedBy=multi-user.target
SVCEOF

    systemctl daemon-reload
    systemctl enable "$SERVICE_NAME"

    ok "Service created: $SERVICE_NAME"
    info "The service will start automatically on boot."
}

# ── Summary & confirm ────────────────────────────────────────
print_summary() {
    echo ""
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  Installation Summary${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "  Binary:      ${GREEN}${INSTALL_DIR}/${BINARY_NAME}${NC}"
    echo -e "  Config:      ${GREEN}${CONFIG_FILE}${NC} (chmod 600)"
    echo -e "  Service:     ${GREEN}${SERVICE_NAME}.service${NC}"
    echo ""
    echo -e "  Device ID:   ${CYAN}${DEVICE_ID}${NC}"
    [ -n "${DEVICE_DESC:-}" ] && echo -e "  Description: ${CYAN}${DEVICE_DESC}${NC}"
    echo -e "  API URL:     ${CYAN}${API_URL}${NC}"
    echo -e "  Serial Port: ${CYAN}${SERIAL_PORT:-auto-detect}${NC}"
    echo -e "  Interval:    ${CYAN}${READING_INTERVAL}s${NC}"
    echo ""
}

start_service() {
    if confirm "Start the service now?"; then
        systemctl start "$SERVICE_NAME"
        sleep 2
        if systemctl is-active --quiet "$SERVICE_NAME"; then
            ok "Service is running!"
            info "View logs: journalctl -u $SERVICE_NAME -f"
        else
            warn "Service failed to start. Check logs:"
            warn "  journalctl -u $SERVICE_NAME --no-pager -n 20"
        fi
    else
        info "Start manually later: sudo systemctl start $SERVICE_NAME"
    fi
}

# ── Self-destruct ─────────────────────────────────────────────
self_delete() {
    echo ""
    if confirm "Installation complete. Delete this installer script?"; then
        if [ -n "$SELF_PATH" ] && [ -f "$SELF_PATH" ]; then
            rm -f "$SELF_PATH"
            ok "Installer deleted."
        else
            info "Installer was piped via curl — nothing to delete."
        fi
    fi
}

# ── Uninstall function (hidden flag: --uninstall) ─────────────
uninstall() {
    echo -e "${BOLD}Uninstalling IoT Device...${NC}"
    systemctl stop "$SERVICE_NAME" 2>/dev/null || true
    systemctl disable "$SERVICE_NAME" 2>/dev/null || true
    rm -f "$SERVICE_FILE"
    systemctl daemon-reload

    if confirm "Remove binary at ${DEFAULT_INSTALL_DIR}?"; then
        rm -rf "$DEFAULT_INSTALL_DIR"
        ok "Binary removed."
    fi

    if confirm "Remove config at ${CONFIG_DIR}?"; then
        rm -rf "$CONFIG_DIR"
        ok "Config removed."
    fi

    ok "Uninstall complete."
    exit 0
}

# ══════════════════════════════════════════════════════════════
# Main
# ══════════════════════════════════════════════════════════════
main() {
    # Hidden flags
    case "${1:-}" in
        --uninstall) uninstall ;;
        --help|-h)
            echo "Usage: sudo ./install.sh [--uninstall]"
            exit 0
            ;;
    esac

    preflight
    choose_install_dir
    download_binary
    setup_device
    write_config
    create_service
    print_summary

    if confirm "Everything looks correct?"; then
        ok "Installation confirmed."
        start_service
        self_delete
    else
        warn "Installation not confirmed."
        info "Config saved at $CONFIG_FILE — edit manually and re-run."
    fi

    echo ""
    echo -e "${BOLD}Useful commands:${NC}"
    echo "  sudo systemctl status $SERVICE_NAME     # Check status"
    echo "  sudo journalctl -u $SERVICE_NAME -f     # Follow logs"
    echo "  sudo systemctl restart $SERVICE_NAME    # Restart"
    echo "  sudo nano $CONFIG_FILE                  # Edit config"
    echo "  sudo ./install.sh --uninstall           # Remove everything"
    echo ""
    ok "Done."
}

main "$@"
