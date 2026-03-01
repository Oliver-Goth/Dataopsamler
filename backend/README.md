# Backend — IoT Platform API

FastAPI-based backend API server for the IoT electricity monitoring platform.

## Architecture

```
backend/
├── app/
│   ├── main.py           # FastAPI application entry point
│   ├── api/
│   │   ├── __init__.py
│   │   ├── deps.py       # Shared dependencies (DB, auth)
│   │   └── v1/
│   │       ├── __init__.py
│   │       ├── router.py # API v1 router aggregation
│   │       ├── device.py # Device data endpoints
│   │       └── auth.py   # Authentication endpoints
│   ├── core/
│   │   ├── __init__.py
│   │   ├── config.py     # Settings from environment
│   │   └── security.py   # JWT token utilities
│   ├── models/
│   │   ├── __init__.py
│   │   └── device.py     # Pydantic schemas
│   └── db/
│       ├── __init__.py
│       └── session.py    # Database session (placeholder)
├── tests/
│   ├── __init__.py
│   └── test_device.py
├── requirements.txt
├── Dockerfile
└── README.md
```

## Quick Start

```bash
# Create virtual environment
python -m venv venv
source venv/bin/activate  # Linux/Mac
# venv\Scripts\activate   # Windows

# Install dependencies
pip install -r requirements.txt

# Copy and configure environment
cp ../.env.example .env

# Run development server
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000
```

## API Endpoints

| Method | Path                  | Description             |
| ------ | --------------------- | ----------------------- |
| `POST` | `/api/v1/device/data` | Receive device readings |
| `GET`  | `/api/v1/device/data` | Query device readings   |
| `POST` | `/api/v1/auth/token`  | Get JWT access token    |
| `GET`  | `/api/v1/health`      | Health check            |

## Authentication

- Device-to-backend: API key via `X-API-Key` header
- Dashboard-to-backend: JWT Bearer tokens

## Environment Variables

See `../.env.example` for all configuration options.
