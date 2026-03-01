"""Unit tests for the device data API endpoints.

Covers:
- Device data ingestion (POST /api/v1/device/data)
- Device data query (GET /api/v1/device/data)
- API key validation
- JWT authentication for read access
"""

import pytest
from fastapi.testclient import TestClient

from app.core.config import settings


# ── POST /api/v1/device/data ──────────────────────────────────

class TestReceiveDeviceData:
    """Tests for the device data ingest endpoint."""

    @pytest.mark.unit
    def test_requires_api_key(self, client: TestClient, device_payload: dict):
        """Reject requests without X-API-Key header."""
        response = client.post("/api/v1/device/data", json=device_payload)
        assert response.status_code in (403, 422)

    @pytest.mark.unit
    def test_rejects_invalid_api_key(self, client: TestClient, device_payload: dict):
        """Reject requests with an incorrect API key."""
        response = client.post(
            "/api/v1/device/data",
            json=device_payload,
            headers={"X-API-Key": "wrong-key"},
        )
        assert response.status_code == 403

    @pytest.mark.unit
    def test_accepts_valid_payload(self, client: TestClient, api_key: str, device_payload: dict):
        """Accept a well-formed payload with a valid API key."""
        response = client.post(
            "/api/v1/device/data",
            json=device_payload,
            headers={"X-API-Key": api_key},
        )
        assert response.status_code == 201
        data = response.json()
        assert data["device_id"] == device_payload["device_id"]
        assert data["total_energy"] == device_payload["total_energy"]
        assert "received_at" in data

    @pytest.mark.unit
    def test_rejects_incomplete_payload(self, client: TestClient, api_key: str):
        """Reject payloads missing required fields."""
        response = client.post(
            "/api/v1/device/data",
            json={"device_id": "incomplete"},
            headers={"X-API-Key": api_key},
        )
        assert response.status_code == 422

    @pytest.mark.unit
    def test_optional_fields_default_to_none(self, client: TestClient, api_key: str, device_payload: dict):
        """Optional fields (et_current_neutral, et_run_hours) default to None."""
        response = client.post(
            "/api/v1/device/data",
            json=device_payload,
            headers={"X-API-Key": api_key},
        )
        assert response.status_code == 201
        data = response.json()
        assert data.get("et_current_neutral") is None
        assert data.get("et_run_hours") is None


# ── GET /api/v1/device/data ───────────────────────────────────

class TestGetDeviceData:
    """Tests for the device data query endpoint."""

    @pytest.mark.unit
    def test_requires_auth(self, client: TestClient):
        """Reject unauthenticated GET requests."""
        response = client.get("/api/v1/device/data")
        assert response.status_code == 401

    @pytest.mark.unit
    def test_returns_data_with_auth(self, client: TestClient, auth_headers: dict):
        """Authenticated requests return device readings."""
        response = client.get("/api/v1/device/data", headers=auth_headers)
        assert response.status_code == 200
        assert isinstance(response.json(), list)

    @pytest.mark.unit
    def test_filter_by_device_id(
        self, client: TestClient, api_key: str, auth_headers: dict, device_payload: dict
    ):
        """Filter readings by device_id query parameter."""
        # Ingest a reading
        client.post(
            "/api/v1/device/data",
            json=device_payload,
            headers={"X-API-Key": api_key},
        )
        # Query with matching device_id
        response = client.get(
            "/api/v1/device/data",
            params={"device_id": device_payload["device_id"]},
            headers=auth_headers,
        )
        assert response.status_code == 200
        results = response.json()
        assert all(r["device_id"] == device_payload["device_id"] for r in results)

    @pytest.mark.unit
    def test_limit_parameter(self, client: TestClient, auth_headers: dict):
        """Ensure limit parameter caps the result set."""
        response = client.get(
            "/api/v1/device/data",
            params={"limit": 1},
            headers=auth_headers,
        )
        assert response.status_code == 200
        assert len(response.json()) <= 1
