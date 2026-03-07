# IoT Platform — Electricity Monitoring System

A production-grade monorepo for an IoT electricity monitoring platform, comprising a Raspberry Pi device reader, a backend API, an NGINX gateway, a monitoring stack, and a web dashboard.

## Architecture

```
iot-platform/
│
├── device/              ← Raspberry Pi client (Rust, RS485/MODBUS RTU)
├── backend/             ← API server (Python, FastAPI, Prometheus metrics)
├── frontend/            ← Dashboard (React, TypeScript, Vite)
├── gateway/             ← NGINX reverse proxy (TLS, rate limiting, security headers)
├── monitoring/          ← Prometheus + Grafana (auto-provisioned dashboards)
│   ├── prometheus/      ← Scrape config
│   └── grafana/         ← Datasources, dashboards, provisioning
├── infrastructure/      ← Docker, nginx, k8s configs (legacy)
├── .github/workflows/   ← CI/CD pipelines
├── docs/                ← Additional documentation
├── docker-compose.yml   ← Full-stack orchestration
└── .env.example         ← Environment variables template
```

## Architecture Diagram

```
                          ┌────────────────────────────────────────────────┐
                          │              Docker Network (internal)         │
                          │                                                │
┌──────────────┐  HTTPS   │  ┌───────────┐   HTTP    ┌──────────────┐      │
│   Device     │───────────> │  Gateway  │───────   >│   Backend    │      │
│  (Rust/RPi)  │          │  │  (NGINX)  │           │  (FastAPI)   │      │
└──────────────┘          │  │           │           │              │      │
                          │  │  :80/:443 │           │  :8000       │      │
┌──────────────┐  HTTPS   │  │  (ext)    │           │  (internal)  │      │
│  Dashboard   │───────────> │           │           └──────┬───────┘      │
│  (Browser)   │          │  └─────┬─────┘                  │              │
└──────────────┘          │        │                   SQL  │              │
                          │        │                        v              │
                          │        │              ┌──────────────┐         │
                          │        │              │  PostgreSQL  │         │
                          │        │              │  :5432 (int) │         │
                          │        │              └──────────────┘         │
                          │        │                                       │
                          │  ┌─────v───────────────────────────────────┐   │
                          │  │         Monitoring Network (internal)   │   │
                          │  │                                         │   │
                          │  │  ┌────────────┐     ┌────────────────┐  │   │
                          │  │  │ Prometheus │<────│ NGINX Exporter │  │   │
                          │  │  │  :9090     │     │  :9113         │  │   │
                          │  │  └─────┬──────┘     └────────────────┘  │   │
                          │  │        │                                │   │
                          │  │        v                                │   │
                          │  │  ┌────────────┐                         │   │
                          │  │  │  Grafana   │  Dev access: :3001      │   │
                          │  │  │  :3000     │                         │   │
                          │  │  └────────────┘                         │   │
                          │  └─────────────────────────────────────────┘   │
                          └────────────────────────────────────────────────┘

External ports: 80 (HTTP→HTTPS redirect), 443 (HTTPS), 3001 (Grafana dev)
All other services: internal only — not reachable from outside Docker.
```

## Data Flow

```
Device → Gateway (HTTPS + API Key) → Backend API → PostgreSQL
Dashboard → Gateway (HTTPS + JWT) → Backend API → PostgreSQL
Prometheus → Backend /metrics (internal scrape)
Prometheus → NGINX Exporter (gateway metrics)
Grafana → Prometheus (datasource, auto-provisioned)
```

- **Device** reads electricity meters via RS485/MODBUS RTU, sends data through the **Gateway** to the **Backend**.
- **Backend** stores data in PostgreSQL and serves it via REST API.
- **Frontend** displays real-time and historical readings via the Gateway.
- **Gateway** enforces HTTPS, rate limiting, security headers, and routes traffic.
- **Prometheus** scrapes backend and gateway metrics on the internal network.
- **Grafana** visualises metrics with pre-configured dashboards.

## Quick Start

### 1. Clone and configure

```bash
git clone <repo-url>
cd iot-platform
cp .env.example .env
# Edit .env with your secrets
```

### 2. Start full stack

```bash
docker compose up -d --build
```

Services available:
| Service | URL | Notes |
|------------|---------------------------------------|------------------------------------|
| Gateway | https://localhost | Self-signed cert in dev |
| API Docs | https://localhost/docs | Swagger UI via gateway |
| Health | https://localhost/health | Gateway health |
| Grafana | http://localhost:3001 | Dev direct access (admin/admin) |
| Prometheus | https://localhost/monitoring/prometheus| Basic auth (admin/monitoring) |

### 3. Install device (on Raspberry Pi)

The device ships as a single ARM64 binary with a guided terminal installer.

**One-line install (from GitHub):**

```bash
curl -fsSL https://raw.githubusercontent.com/Oliver-Goth/Dataopsamler/main/device/install.sh | sudo bash
```

**Or download from CI artifacts:**

```bash
# Download binary + installer from GitHub Actions
gh run download --repo Oliver-Goth/Dataopsamler --name device-arm64 --dir ./iot-install
cd iot-install
chmod +x install.sh
sudo ./install.sh
```

The installer will guide you through:

| Step                 | What it asks                                           |
| -------------------- | ------------------------------------------------------ |
| 1. Install directory | Where to place the binary (default: `/opt/iot-device`) |
| 2. Download binary   | Auto-downloads from GitHub Releases or Actions         |
| 3a. Device identity  | Device name (required) + description (optional)        |
| 3b. Authentication   | API key (shared secret matching backend) + API URL     |
| 3c. Network          | WiFi (SSID + password) or Ethernet (auto-detect)       |
| 3d. Serial port      | RS485 adapter path + baud rate + reading interval      |
| 4. Finalize          | Writes config, creates systemd service, tests API      |

Config is stored securely:

```
/etc/iot-device/config.env   (mode 600, root-only)
```

Contents:

```env
DEVICE_ID=...
API_BASE_URL=https://your-server/api
API_KEY=...
SERIAL_PORT=/dev/ttyUSB0
SERIAL_BAUD_RATE=9600
READING_INTERVAL=5
RUST_LOG=info
```

After installation:

```bash
sudo systemctl start iot-device     # Start the service
sudo journalctl -u iot-device -f    # Live logs
sudo cat /etc/iot-device/config.env # View config
```

The installer self-deletes after confirming everything is installed.

### 3b. Run device in dev mode (no hardware)

```bash
cd device
cp .env.example .env
# Edit .env: set API_BASE_URL=https://<gateway-host>, API_KEY, SERIAL_PORT

# Test mode (no hardware):
TEST_MODE=1 cargo run

# Production:
cargo run --release
```

### 4. Run frontend (dev mode)

```bash
cd frontend
pnpm install
pnpm run dev
```

---

## Monitoring

### Prometheus

Prometheus scrapes two targets on the internal Docker network:

| Target            | Endpoint                      | Metrics                                                                              |
| ----------------- | ----------------------------- | ------------------------------------------------------------------------------------ |
| Backend (FastAPI) | `backend:8000/metrics`        | `http_requests_total`, `http_request_duration_seconds`, `device_data_ingested_total` |
| Gateway (NGINX)   | `nginx-exporter:9113/metrics` | `nginx_http_requests_total`, `nginx_connections_active`, etc.                        |

Config: `monitoring/prometheus/prometheus.yml`

### Grafana

Grafana auto-provisions on startup:

- **Datasource**: Prometheus (internal URL `http://prometheus:9090`)
- **Dashboard**: "IoT Platform Overview" with panels for:
  - API requests/sec
  - Error rates (5xx)
  - Request latency (p50/p95/p99)
  - Device data ingestion rate
  - Active devices
  - NGINX connections / requests

### How to access metrics

1. **Grafana** (dev): http://localhost:3001 — login `admin` / `admin`
2. **Prometheus** (via gateway): https://localhost/monitoring/prometheus — login `admin` / `monitoring`
3. **Raw metrics**: `docker exec iot-backend curl http://localhost:8000/metrics`

---

## Testing

### Backend tests

```bash
cd backend
pip install -r requirements.txt

# Run all unit tests with coverage
pytest -m unit -v --cov=app --cov-report=term-missing

# Run integration tests (requires running docker compose stack)
INTEGRATION_TEST_URL=https://localhost pytest -m integration -v
```

Test files:
| File | Coverage |
|-------------------------|--------------------------------------------|
| `tests/test_security.py` | JWT creation, verification, expiry, tampering |
| `tests/test_auth.py` | Login flow, credential validation |
| `tests/test_device.py` | Device data ingestion, API key, querying |
| `tests/test_health_metrics.py` | Health endpoint, Prometheus metrics |
| `tests/test_integration.py` | Full Device→Gateway→Backend flow |

### Device tests

```bash
cd device
cargo test --verbose
```

Covers: CRC-16 calculation, config defaults, retry logic with backoff, offline buffering, config polling.

---

## CI/CD

GitHub Actions pipeline (`.github/workflows/ci.yml`):

| Job                | Trigger   | What it does                                        |
| ------------------ | --------- | --------------------------------------------------- |
| `device-lint`      | PR + push | `cargo fmt --check` + `cargo clippy`                |
| `device-test`      | PR + push | `cargo test`                                        |
| `device-build-arm` | main only | Cross-compile for Raspberry Pi (ARM64)              |
| `backend-lint`     | PR + push | `ruff check` + `ruff format --check`                |
| `backend-test`     | PR + push | `pytest -m unit` with coverage (test DB container)  |
| `backend-docker`   | PR + push | Build Docker image                                  |
| `gateway-docker`   | PR + push | Build Gateway Docker image                          |
| `frontend-lint`    | PR + push | ESLint + Vite build                                 |
| `integration-test` | PR + push | Full stack via `docker compose` + integration tests |

The build **fails** if any test fails.

---

## Security

| Layer      | Measure                                                             |
| ---------- | ------------------------------------------------------------------- |
| Gateway    | HTTPS (TLS 1.2+), HSTS, X-Frame-Options, CSP, nosniff               |
| Gateway    | Rate limiting: 5 req/s (auth), 20 req/s (global), 30 req/s (device) |
| Gateway    | Request size limit: 2 MB                                            |
| Gateway    | Basic auth on monitoring endpoints                                  |
| Backend    | JWT authentication (HS256)                                          |
| Backend    | API key authentication for devices                                  |
| Backend    | Not exposed externally (internal Docker network only)               |
| Database   | Not exposed externally (internal Docker network only)               |
| Monitoring | Internal network only; Grafana on optional dev port                 |

---

## Components

| Component      | Tech Stack                         | Location          |
| -------------- | ---------------------------------- | ----------------- |
| Device         | Rust, tokio, serialport, reqwest   | `device/`         |
| Backend        | Python, FastAPI, prometheus-client | `backend/`        |
| Frontend       | React, TypeScript, Vite            | `frontend/`       |
| Gateway        | NGINX, TLS, rate limiting          | `gateway/`        |
| Monitoring     | Prometheus, Grafana                | `monitoring/`     |
| Infrastructure | Docker, k8s                        | `infrastructure/` |

## License

MIT
