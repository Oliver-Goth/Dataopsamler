# IoT Platform — Electricity Monitoring System

A production-grade monorepo for an IoT electricity monitoring platform, comprising a Raspberry Pi device reader, a backend API, an NGINX gateway, a monitoring stack, and a web dashboard.

## Architecture

```
iot-platform/
│
├── device/              ← Raspberry Pi client (Rust, RS485/MODBUS RTU)
├── backend/             ← API server (Rust, Axum, Prometheus metrics)
│   └── db/              ← SQL init scripts (auto-run on first startup)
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

## Deployment

Pushes to `master` deploy to a Hetzner server through GitHub Actions. See [docs/DEPLOYMENT_HETZNER.md](docs/DEPLOYMENT_HETZNER.md) for the server setup, required GitHub secrets, and verification commands.

## Architecture Diagram

```
                          ┌────────────────────────────────────────────────┐
                          │              Docker Network (internal)         │
                          │                                                │
┌──────────────┐  HTTPS   │  ┌───────────┐   HTTP    ┌──────────────┐      │
│   Device     │───────────> │  Gateway  │───────   >│   Backend    │      │
│  (Rust/RPi)  │          │  │  (NGINX)  │           │ (Rust/Axum)  │      │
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
| Backend health | https://localhost/api/v1/health | JSON status |
| Login | https://localhost/api/v1/auth/login | POST form (username, password) |
| Grafana | http://localhost:3001 | Dev direct access (admin/admin) |
| Prometheus | https://localhost/monitoring/prometheus| Basic auth (admin/monitoring) |

On first startup the backend connects to PostgreSQL, detects an empty database, and
automatically runs the 7 SQL scripts in `backend/db/` to create tables, indexes,
functions, triggers, grants, and a seed `admin` user (password `changeme`).

### 2b. First login

Once the stack is healthy, log in via the API:

```bash
curl -k -X POST https://localhost/api/v1/auth/login \
  -d "username=admin" -d "password=changeme"
```

Response contains a JWT in `access_token`. Use it as `Authorization: Bearer <token>`
for all protected endpoints. **Change the admin password immediately in production.**

### 2c. Register a device (pairing flow)

Devices authenticate with a per-device API key, issued through a one-time
registration code generated by an admin:

```bash
# 1. Admin generates a registration code (requires JWT)
curl -k -X POST https://localhost/api/v1/devices/code \
  -H "Authorization: Bearer <admin_jwt>"
# → { "code": "ABC123", "expires_at": "..." }

# 2. Device redeems the code to receive its credentials
curl -k -X POST https://localhost/api/v1/devices/register \
  -H "Content-Type: application/json" \
  -d '{ "code": "ABC123", "name": "meter-livingroom" }'
# → { "device_id": "...", "api_key": "..." }
```

The returned `device_id` and `api_key` are what you enter during the device
installer (step 3 below).

### 3. Install device (on Raspberry Pi)

The device ships as a single ARM64 binary with a guided terminal installer.

**One-line install (from GitHub):**

```bash
curl -kfsSL -o install.sh https://46.225.130.195/downloads/install.sh
chmod +x install.sh
sudo ./install.sh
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

| Target          | Endpoint                      | Metrics                                                                              |
| --------------- | ----------------------------- | ------------------------------------------------------------------------------------ |
| Backend (Axum)  | `backend:8000/metrics`        | `http_requests_total`, `http_request_duration_seconds`, `device_data_ingested_total` |
| Gateway (NGINX) | `nginx-exporter:9113/metrics` | `nginx_http_requests_total`, `nginx_connections_active`, etc.                        |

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
cargo test
```

Integration tests use `axum-test` and run the full router in-process — no
database or network required. Coverage:
| Test | What it covers |
|-------------------------------|-----------------------------------------------|
| `health_returns_200` | Health endpoint |
| `login_success`/`bad_password`| JWT login flow |
| `submit_data_with_api_key` | Device data ingestion + API key auth |
| `submit_data_bad_api_key` | Rejects invalid API keys |
| `get_data_requires_jwt` | Protected endpoints reject unauth |
| `get_data_with_jwt` | Protected endpoints accept valid JWT |
| `metrics_endpoint_returns_text`| Prometheus exposition format |
| `full_registration_flow` | Code generation → device register → submit |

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
| `backend-lint`     | PR + push | `cargo fmt --check` + `cargo clippy`                |
| `backend-test`     | PR + push | `cargo test` (integration tests via axum-test)      |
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

| Component      | Tech Stack                           | Location          |
| -------------- | ------------------------------------ | ----------------- |
| Device         | Rust, tokio, serialport, reqwest     | `device/`         |
| Backend        | Rust, Axum, tokio-postgres, JWT      | `backend/`        |
| Database       | PostgreSQL 16 (auto-init on startup) | `backend/db/`     |
| Frontend       | React, TypeScript, Vite              | `frontend/`       |
| Gateway        | NGINX, TLS, rate limiting            | `gateway/`        |
| Monitoring     | Prometheus, Grafana                  | `monitoring/`     |
| Infrastructure | Docker, k8s                          | `infrastructure/` |

---

## Database

The backend ships with embedded SQL init scripts (`backend/db/01..07-*.sql`) that
are run **automatically on startup** when the schema is missing.

| Script                    | Creates                                                        |
| ------------------------- | -------------------------------------------------------------- |
| `01-extensions-roles.sql` | `uuid-ossp`, `pgcrypto`, `iot_readonly`/`iot_readwrite` roles  |
| `02-tables.sql`           | `users`, `devices`, `api_keys`, `device_readings`, `audit_log` |
| `03-indexes.sql`          | 7 performance indexes                                          |
| `04-functions.sql`        | bcrypt hash/verify, audit log, stats, downsampling             |
| `05-triggers.sql`         | `updated_at` triggers, device `last_seen` updater              |
| `06-grants.sql`           | Default privileges for read/readwrite roles                    |
| `07-seed.sql`             | Default `admin` user + `device-001`                            |

The backend checks `information_schema.tables` for `users` on startup. If the
table exists, init is skipped. Otherwise all 7 scripts run in order.

### Local development against your own PostgreSQL

If you prefer to use a local PostgreSQL instance instead of the Dockerised one,
set `DATABASE_URL` in `.env`:

```env
DATABASE_URL=postgresql://<user>:<password>@localhost:5432/<dbname>
```

The user must have privileges to `CREATE EXTENSION` and `CREATE ROLE`
(superuser is simplest for dev).

### Manual init (optional)

```bash
psql -h localhost -U <user> -d <dbname> -f backend/db/01-extensions-roles.sql
# ...repeat for 02 through 07 in order
```

---

## Production Deployment

### TLS certificates

Replace the self-signed dev certs in `gateway/certs/` with real ones (e.g.
Let's Encrypt):

```bash
sudo certbot certonly --standalone -d your-domain.example.com
sudo cp /etc/letsencrypt/live/your-domain.example.com/fullchain.pem gateway/certs/server.crt
sudo cp /etc/letsencrypt/live/your-domain.example.com/privkey.pem   gateway/certs/server.key
docker compose restart gateway
```

### Hardening checklist

- [ ] Generate strong random `SECRET_KEY` (`openssl rand -hex 32`)
- [ ] Generate strong `POSTGRES_PASSWORD`
- [ ] Change `admin` password immediately after first login
- [ ] Remove dev port mapping `5432:5432` from `postgres` service
- [ ] Remove dev port mapping `3001:3000` from `grafana` service
- [ ] Set strong `GRAFANA_PASSWORD` and `MONITORING_PASSWORD`
- [ ] Configure firewall: only ports 80/443 exposed publicly
- [ ] Set `DEBUG=false` in `.env`

### Scaling

The backend is stateless behind the gateway. Add replicas:

```yaml
backend:
  deploy:
    replicas: 3
```

The gateway will round-robin via the Docker DNS resolver.

---

## Backup & Recovery

### Backup PostgreSQL

```bash
docker exec iot-postgres pg_dump -U iot_user iot_platform | gzip > backup-$(date +%F).sql.gz
```

Schedule via cron / systemd timer.

### Restore

```bash
gunzip -c backup-2026-04-28.sql.gz | docker exec -i iot-postgres psql -U iot_user iot_platform
```

### Volumes

Persistent data lives in named Docker volumes:

| Volume                         | Contains                 |
| ------------------------------ | ------------------------ |
| `dataopsamler_postgres_data`   | All database files       |
| `dataopsamler_grafana_data`    | Grafana settings/users   |
| `dataopsamler_prometheus_data` | TSDB (30 days retention) |

Back these up too if you can't recreate them from configs.

---

## Updating

### Backend / Gateway / Monitoring

```bash
git pull
docker compose up -d --build
```

The backend will detect any schema gaps on startup. For breaking schema
changes, add a new `backend/db/08-*.sql` migration file — it will be picked
up automatically on next start.

### Device (remote update)

The device polls the backend for config changes. To roll out a new binary:

```bash
gh run download --name device-arm64 --dir /tmp/iot-update
sudo systemctl stop iot-device
sudo cp /tmp/iot-update/iot-device /opt/iot-device/iot-device
sudo systemctl start iot-device
```

---

## End-to-End User Journey

```
1. Operator clones repo, copies .env.example to .env, edits secrets
2. `docker compose up -d --build`  →  full stack starts
   ├── postgres comes up
   ├── backend auto-runs SQL init  →  schema + admin user seeded
   ├── gateway issues TLS, proxies all traffic
   └── prometheus + grafana auto-provision dashboards
3. Operator logs in:  POST /api/v1/auth/login (admin / changeme) → JWT
4. Operator changes admin password
5. Operator generates a registration code:  POST /api/v1/devices/code → "ABC123"
6. Field tech installs device on Raspberry Pi:
  curl -kfsSL -o install.sh https://46.225.130.195/downloads/install.sh
  chmod +x install.sh
  sudo ./install.sh
   ├── Enters device name, paste registration code (or paired API key)
   ├── Configures network + serial port
   └── systemd starts iot-device service
7. Device reads meter every N seconds, posts via HTTPS to gateway
8. Backend stores readings in device_readings table, updates last_seen
9. Operator views dashboard:  https://localhost  → live readings + graphs
10. Grafana shows API/device metrics, Prometheus alerts on errors
```

---

## Troubleshooting

| Symptom                                      | Cause / Fix                                                                                    |
| -------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| `port 5432 already in use`                   | Local PostgreSQL is running. Stop it or remove the `5432:5432` mapping from docker-compose.    |
| Backend container exits silently with code 0 | Stale build cache — rebuild with `docker compose build --no-cache backend`.                    |
| `permission denied to create extension`      | Database user lacks superuser. Grant it or run init scripts as `postgres`.                     |
| Backend logs `database init failed`          | Check `DATABASE_URL` reachable from the container. Backend continues with in-memory store.     |
| `database "Datacollector" does not exist`    | PostgreSQL lowercases unquoted identifiers. Quote the name: `CREATE DATABASE "Datacollector"`. |
| Self-signed cert warning in browser          | Expected in dev. Replace certs in `gateway/certs/` for production.                             |
| Device returns `401 Unauthorized`            | API key in `/etc/iot-device/config.env` doesn't match a registered device. Re-register.        |
| pgAdmin doesn't show new tables              | Right-click `Tables` \u2192 `Refresh`. pgAdmin caches the schema tree.                         |
| Grafana dashboard empty                      | Wait 30s for Prometheus to scrape. Check `https://localhost/monitoring/prometheus/targets`.    |

---

## License

MIT
