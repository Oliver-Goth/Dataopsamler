# Backend — Rust / Axum

IoT Platform API built with **Axum 0.8** on **Tokio**.

## Stack

| Component      | Crate                                 |
| -------------- | ------------------------------------- |
| HTTP framework | axum 0.8                              |
| Async runtime  | tokio (full)                          |
| JWT auth       | jsonwebtoken 9                        |
| Metrics        | metrics + metrics-exporter-prometheus |
| CORS / tracing | tower-http 0.6                        |
| Serialization  | serde / serde_json                    |

## Quick start

```bash
# Run locally (needs Rust toolchain)
cd backend
cp ../.env.example .env   # or set SECRET_KEY / API_KEY env vars
cargo run

# Run tests
cargo test
```

## API endpoints

| Method | Path                       | Auth               | Description                |
| ------ | -------------------------- | ------------------ | -------------------------- |
| GET    | `/api/v1/health`           | —                  | Health check               |
| POST   | `/api/v1/auth/token`       | Form (user/pass)   | User login → JWT           |
| POST   | `/api/v1/auth/device`      | JSON (id/secret)   | Device login → JWT         |
| POST   | `/api/v1/device/data`      | `X-API-Key` header | Submit meter reading       |
| POST   | `/api/v1/device/data/v2`   | Device JWT         | Submit meter reading (v2)  |
| GET    | `/api/v1/device/data`      | User JWT           | Query stored readings      |
| POST   | `/api/v1/devices/code`     | User JWT           | Generate registration code |
| POST   | `/api/v1/devices/register` | — (public)         | Register device with code  |
| GET    | `/metrics`                 | —                  | Prometheus metrics         |

## Project structure

```
backend/
├── Cargo.toml
├── Dockerfile          # Multi-stage Rust build
├── db/                 # PostgreSQL init scripts (01-07)
├── src/
│   ├── main.rs         # Entry-point, server setup
│   ├── lib.rs          # Crate root (module declarations)
│   ├── auth.rs         # JWT create / verify
│   ├── config.rs       # Env-based configuration
│   ├── metrics.rs      # Prometheus metrics middleware
│   ├── models.rs       # Request / response structs
│   ├── state.rs        # Shared AppState (in-memory stores)
│   └── routes/
│       ├── mod.rs      # Router assembly
│       ├── auth.rs     # /auth/* handlers
│       ├── device.rs   # /device/data handlers
│       ├── devices.rs  # /devices/* (registration)
│       └── health.rs   # /health
└── tests/
    └── api_tests.rs    # Integration tests (axum-test)
```
