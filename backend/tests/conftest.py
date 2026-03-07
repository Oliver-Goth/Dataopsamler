"""Shared test fixtures for backend tests."""

import pytest
from fastapi.testclient import TestClient

from app.core.config import settings
from app.core.security import create_access_token
from app.main import app


@pytest.fixture()
def client():
    """FastAPI TestClient (synchronous)."""
    with TestClient(app) as c:
        yield c


@pytest.fixture()
def api_key() -> str:
    """Valid API key from settings."""
    return settings.API_KEY


@pytest.fixture()
def auth_headers() -> dict:
    """Authorization headers with a valid JWT token."""
    token = create_access_token(subject="testuser")
    return {"Authorization": f"Bearer {token}"}


@pytest.fixture()
def device_payload() -> dict:
    """A valid device data payload for POST /api/v1/device/data."""
    return {
        "device_id": "device-test-001",
        "timestamp": "2026-03-01T10:00:00Z",
        "total_energy": 150.5,
        "power": 3000.0,
        "apparent_power": 3100.0,
        "reactive_power": 400.0,
        "voltage_ln": 230.0,
        "voltage_ll": 400.0,
        "power_factor": 0.96,
        "frequency": 50.0,
        "phase_sequence": 0,
        "voltage_l1_l2": 400.1,
        "voltage_l2_l3": 399.8,
        "voltage_l3_l1": 400.3,
        "phase_l1_voltage": 230.1,
        "phase_l1_current": 13.0,
    }
