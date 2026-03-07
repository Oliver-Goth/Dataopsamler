"""Unit tests for the health and metrics endpoints."""

import pytest
from fastapi.testclient import TestClient


class TestHealth:
    """Tests for GET /api/v1/health."""

    @pytest.mark.unit
    def test_health_check(self, client: TestClient):
        response = client.get("/api/v1/health")
        assert response.status_code == 200
        assert response.json()["status"] == "ok"

    @pytest.mark.unit
    def test_root_endpoint(self, client: TestClient):
        response = client.get("/")
        assert response.status_code == 200
        assert "message" in response.json()


class TestMetrics:
    """Tests for GET /metrics (Prometheus)."""

    @pytest.mark.unit
    def test_metrics_endpoint_returns_prometheus_format(self, client: TestClient):
        response = client.get("/metrics")
        assert response.status_code == 200
        assert "text/plain" in response.headers.get(
            "content-type", ""
        ) or "text/plain" in response.headers.get("content-type", "openmetrics")
        body = response.text
        # Should contain at least the standard process metrics or our custom ones
        assert "http_requests_total" in body or "python_info" in body

    @pytest.mark.unit
    def test_metrics_include_custom_counters(self, client: TestClient):
        """After making requests, our custom counters should appear."""
        # Make a request first to generate metric data
        client.get("/api/v1/health")
        response = client.get("/metrics")
        assert response.status_code == 200
        body = response.text
        assert "http_requests_total" in body
