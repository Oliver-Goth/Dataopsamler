"""Unit tests for the authentication endpoints.

Covers:
- Token issuance with valid credentials
- Rejection of invalid credentials
- Token format validation
"""

import pytest
from fastapi.testclient import TestClient


class TestAuthToken:
    """Tests for POST /api/v1/auth/token."""

    @pytest.mark.unit
    def test_valid_credentials(self, client: TestClient):
        """Login with correct demo credentials returns a JWT."""
        response = client.post(
            "/api/v1/auth/token",
            data={"username": "admin", "password": "changeme"},
        )
        assert response.status_code == 200
        data = response.json()
        assert "access_token" in data
        assert data["token_type"] == "bearer"
        assert len(data["access_token"]) > 20

    @pytest.mark.unit
    def test_invalid_password(self, client: TestClient):
        """Wrong password returns 401."""
        response = client.post(
            "/api/v1/auth/token",
            data={"username": "admin", "password": "wrong"},
        )
        assert response.status_code == 401

    @pytest.mark.unit
    def test_unknown_user(self, client: TestClient):
        """Unknown username returns 401."""
        response = client.post(
            "/api/v1/auth/token",
            data={"username": "nonexistent", "password": "anything"},
        )
        assert response.status_code == 401

    @pytest.mark.unit
    def test_missing_credentials(self, client: TestClient):
        """Missing form data returns 422."""
        response = client.post("/api/v1/auth/token")
        assert response.status_code == 422


class TestAuthFlow:
    """End-to-end: login → use token → access protected route."""

    @pytest.mark.unit
    def test_token_grants_access(self, client: TestClient):
        """A token obtained from /auth/token grants access to protected endpoints."""
        # Step 1: login
        login = client.post(
            "/api/v1/auth/token",
            data={"username": "admin", "password": "changeme"},
        )
        assert login.status_code == 200
        token = login.json()["access_token"]

        # Step 2: access protected endpoint
        response = client.get(
            "/api/v1/device/data",
            headers={"Authorization": f"Bearer {token}"},
        )
        assert response.status_code == 200
