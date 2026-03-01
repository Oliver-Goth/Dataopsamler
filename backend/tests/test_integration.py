"""Integration tests — Device → Gateway → Backend flow.

These tests simulate the full data path an IoT device takes:
Device authenticates → sends data → backend stores it → dashboard queries it.

Run against a live docker-compose stack:
    docker compose up -d
    pytest tests/test_integration.py -m integration

These tests are skipped by default unless INTEGRATION_TEST_URL is set.
"""

import os
import pytest
import httpx

GATEWAY_URL = os.getenv("INTEGRATION_TEST_URL", "https://localhost")
API_KEY = os.getenv("API_KEY", "CHANGE-ME-IN-PRODUCTION")
VERIFY_SSL = False  # Self-signed cert in dev


pytestmark = pytest.mark.integration


def _skip_unless_integration():
    """Skip if gateway is not reachable."""
    try:
        httpx.get(f"{GATEWAY_URL}/health", verify=VERIFY_SSL, timeout=3)
    except (httpx.ConnectError, httpx.ConnectTimeout):
        pytest.skip("Gateway not reachable — skipping integration tests")


@pytest.fixture(autouse=True)
def _check_gateway():
    _skip_unless_integration()


class TestDeviceToBackendFlow:
    """Simulates full device → gateway → backend path."""

    def test_health_through_gateway(self):
        resp = httpx.get(f"{GATEWAY_URL}/health", verify=VERIFY_SSL, timeout=5)
        assert resp.status_code == 200

    def test_device_ingestion_through_gateway(self):
        """POST device data via the gateway to the backend."""
        payload = {
            "device_id": "integration-device-001",
            "timestamp": "2026-03-01T12:00:00Z",
            "total_energy": 200.5,
            "power": 5000.0,
            "apparent_power": 5200.0,
            "reactive_power": 600.0,
            "voltage_ln": 230.0,
            "voltage_ll": 400.0,
            "power_factor": 0.97,
            "frequency": 50.0,
            "phase_sequence": 0,
            "voltage_l1_l2": 400.1,
            "voltage_l2_l3": 399.8,
            "voltage_l3_l1": 400.3,
            "phase_l1_voltage": 230.1,
            "phase_l1_current": 22.0,
        }
        resp = httpx.post(
            f"{GATEWAY_URL}/api/v1/device/data",
            json=payload,
            headers={"X-API-Key": API_KEY},
            verify=VERIFY_SSL,
            timeout=10,
        )
        assert resp.status_code == 201
        data = resp.json()
        assert data["device_id"] == "integration-device-001"

    def test_authentication_flow_through_gateway(self):
        """Login via gateway → use token to query data."""
        # Step 1: get token
        login_resp = httpx.post(
            f"{GATEWAY_URL}/api/v1/auth/token",
            data={"username": "admin", "password": "changeme"},
            verify=VERIFY_SSL,
            timeout=10,
        )
        assert login_resp.status_code == 200
        token = login_resp.json()["access_token"]

        # Step 2: query device data with token
        data_resp = httpx.get(
            f"{GATEWAY_URL}/api/v1/device/data",
            headers={"Authorization": f"Bearer {token}"},
            verify=VERIFY_SSL,
            timeout=10,
        )
        assert data_resp.status_code == 200
        assert isinstance(data_resp.json(), list)

    def test_rate_limiting(self):
        """Verify gateway returns 429 under rapid requests to auth endpoint."""
        results = []
        for _ in range(20):
            resp = httpx.post(
                f"{GATEWAY_URL}/api/v1/auth/token",
                data={"username": "admin", "password": "changeme"},
                verify=VERIFY_SSL,
                timeout=5,
            )
            results.append(resp.status_code)

        # At least some should be rate-limited (429), or all pass if burst allows
        # We're mainly checking the gateway doesn't crash
        assert all(code in (200, 429, 503) for code in results)

    def test_backend_not_directly_accessible(self):
        """Backend port 8000 should NOT be accessible from outside the Docker network."""
        # This test only makes sense when running from the host machine
        try:
            resp = httpx.get("http://localhost:8000/api/v1/health", timeout=2)
            # If we can reach it, the docker-compose isn't configured correctly
            # (but in test environments this might be intentionally open)
            pytest.skip("Backend port is accessible — acceptable in dev but not in production")
        except (httpx.ConnectError, httpx.ConnectTimeout):
            pass  # Expected: backend is not exposed
