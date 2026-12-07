"""End-to-end integration tests for the IoT Platform.

These tests exercise the full stack via the gateway (HTTPS), once it has been
brought up by ``docker compose up -d --build --wait``. They are invoked by the
``integration-test`` job in ``.github/workflows/ci.yml``::

    pytest backend/tests/test_integration.py -m integration -v

Required environment variables:
    INTEGRATION_TEST_URL  Base URL of the gateway (default ``https://localhost``)
    API_KEY               Device API key (must match the ``API_KEY`` baked into
                          the backend container's ``.env``).
    TEST_USER             Username of a manually provisioned test user.
    TEST_PASSWORD         Password of that test user.
"""

from __future__ import annotations

import os
import time
import uuid

import httpx
import pytest

BASE_URL = os.environ.get("INTEGRATION_TEST_URL", "https://localhost").rstrip("/")
API_KEY = os.environ.get("API_KEY", "ci-test-api-key")
TEST_USER = os.environ.get("TEST_USER", "ci-login-test")
TEST_PASSWORD = os.environ.get("TEST_PASSWORD", "ci-login-test-password")

# The gateway uses a self-signed dev cert; skip TLS verification in CI.
CLIENT_KW = {"verify": False, "timeout": 15.0, "follow_redirects": True}


pytestmark = pytest.mark.integration


def _login(client: httpx.Client) -> str:
    """Log in via the documented ``/api/v1/auth/login`` endpoint and return JWT."""
    resp = client.post(
        f"{BASE_URL}/api/v1/auth/login",
        data={"username": TEST_USER, "password": TEST_PASSWORD},
    )
    assert resp.status_code == 200, resp.text
    token = resp.json()["access_token"]
    assert token, "empty access_token"
    return token


# ---------------------------------------------------------------------------
# Tests
# ---------------------------------------------------------------------------


def test_gateway_health() -> None:
    """The gateway exposes a public ``/health`` for liveness checks."""
    with httpx.Client(**CLIENT_KW) as client:
        # Retry briefly to absorb cold-start jitter inside the runner.
        for _ in range(5):
            resp = client.get(f"{BASE_URL}/health")
            if resp.status_code == 200:
                return
            time.sleep(2)
        pytest.fail(f"gateway /health did not return 200, last status={resp.status_code}")


def test_backend_health_via_gateway() -> None:
    """The backend's /api/v1/health is reachable through the gateway."""
    with httpx.Client(**CLIENT_KW) as client:
        resp = client.get(f"{BASE_URL}/api/v1/health")
        assert resp.status_code == 200, resp.text
        assert resp.json().get("status") == "healthy"


def test_login_and_protected_endpoint() -> None:
    """Login returns a JWT, and the JWT unlocks GET /device/data."""
    with httpx.Client(**CLIENT_KW) as client:
        token = _login(client)
        resp = client.get(
            f"{BASE_URL}/api/v1/device/data",
            headers={"Authorization": f"Bearer {token}"},
        )
        assert resp.status_code == 200, resp.text
        assert isinstance(resp.json(), list)


def test_login_rejects_bad_password() -> None:
    with httpx.Client(**CLIENT_KW) as client:
        resp = client.post(
            f"{BASE_URL}/api/v1/auth/login",
            data={"username": TEST_USER, "password": "definitely-wrong"},
        )
        assert resp.status_code == 401, resp.text


def test_login_rejects_previous_password() -> None:
    with httpx.Client(**CLIENT_KW) as client:
        resp = client.post(
            f"{BASE_URL}/api/v1/auth/login",
            data={"username": TEST_USER, "password": "ci-login-test-old-password"},
        )
        assert resp.status_code == 401, resp.text


@pytest.mark.parametrize("username", ["missing-test-user", "ci-disabled-test"])
def test_login_rejects_missing_or_disabled_user(username: str) -> None:
    with httpx.Client(**CLIENT_KW) as client:
        resp = client.post(
            f"{BASE_URL}/api/v1/auth/login",
            data={"username": username, "password": TEST_PASSWORD},
        )
        assert resp.status_code == 401, resp.text


def test_device_ingestion_with_api_key() -> None:
    """A device can post a reading with the shared API key, then operator can read it back."""
    reading = {
        "device_id": "device-001",
        "timestamp": "2026-01-01T00:00:00Z",
        "total_energy": 1234.5,
        "power": 500.0,
        "apparent_power": 520.0,
        "reactive_power": 100.0,
        "voltage_ln": 230.0,
        "voltage_ll": 400.0,
        "power_factor": 0.96,
        "frequency": 50.0,
        "phase_sequence": 1,
        "voltage_l1_l2": 400.0,
        "voltage_l2_l3": 401.0,
        "voltage_l3_l1": 399.0,
        "phase_l1_voltage": 230.0,
        "phase_l1_current": 2.17,
    }

    with httpx.Client(**CLIENT_KW) as client:
        resp = client.post(
            f"{BASE_URL}/api/v1/device/data",
            json=reading,
            headers={"X-API-Key": API_KEY},
        )
        assert resp.status_code == 200, resp.text
        body = resp.json()
        assert body["device_id"] == "device-001"
        assert body.get("received_at"), body

        # Bad key must be rejected.
        resp = client.post(
            f"{BASE_URL}/api/v1/device/data",
            json=reading,
            headers={"X-API-Key": "definitely-wrong"},
        )
        assert resp.status_code in (401, 403), resp.text


def test_device_registration_flow() -> None:
    """Operator generates a code, a device redeems it, then submits data via device JWT."""
    with httpx.Client(**CLIENT_KW) as client:
        token = _login(client)

        # 1. Operator creates a registration code.
        resp = client.post(
            f"{BASE_URL}/api/v1/devices/code",
            headers={"Authorization": f"Bearer {token}"},
        )
        assert resp.status_code == 200, resp.text
        code = resp.json()["registration_code"]
        assert code

        # 2. Device redeems it.
        device_name = f"integration-{uuid.uuid4().hex[:8]}"
        resp = client.post(
            f"{BASE_URL}/api/v1/devices/register",
            json={
                "registration_code": code,
                "device_name": device_name,
                "device_description": "integration test",
            },
        )
        assert resp.status_code == 200, resp.text
        creds = resp.json()
        device_id = creds["device_id"]
        device_secret = creds["device_secret"]
        assert device_id and device_secret

        # 3. Device authenticates and gets its own JWT.
        resp = client.post(
            f"{BASE_URL}/api/v1/auth/device",
            json={"device_id": device_id, "device_secret": device_secret},
        )
        assert resp.status_code == 200, resp.text
        device_token = resp.json()["access_token"]

        # 4. Device posts a reading using its JWT (v2 endpoint).
        reading = {
            "device_id": device_id,
            "timestamp": "2026-01-01T00:00:00Z",
            "total_energy": 0.0,
            "power": 0.0,
            "apparent_power": 0.0,
            "reactive_power": 0.0,
            "voltage_ln": 0.0,
            "voltage_ll": 0.0,
            "power_factor": 1.0,
            "frequency": 50.0,
            "phase_sequence": 1,
            "voltage_l1_l2": 0.0,
            "voltage_l2_l3": 0.0,
            "voltage_l3_l1": 0.0,
            "phase_l1_voltage": 0.0,
            "phase_l1_current": 0.0,
        }
        resp = client.post(
            f"{BASE_URL}/api/v1/device/data/v2",
            json=reading,
            headers={"Authorization": f"Bearer {device_token}"},
        )
        assert resp.status_code == 200, resp.text


def test_metrics_via_internal_path() -> None:
    """The /metrics endpoint is internal; through the gateway it must NOT be public.

    The gateway only exposes /api/, /health, and /monitoring/* — direct /metrics
    access from the public side should 404.
    """
    with httpx.Client(**CLIENT_KW) as client:
        resp = client.get(f"{BASE_URL}/metrics")
        assert resp.status_code in (401, 403, 404), resp.text


def test_monitoring_requires_basic_auth() -> None:
    with httpx.Client(**CLIENT_KW) as client:
        resp = client.get(f"{BASE_URL}/monitoring/prometheus/")
        assert resp.status_code == 401, resp.text
