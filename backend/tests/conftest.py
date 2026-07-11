"""Pytest configuration for the integration test suite."""

import warnings


def pytest_configure(config):
    config.addinivalue_line(
        "markers",
        "integration: end-to-end tests that require the full docker compose stack",
    )
    # The integration tests intentionally talk to a self-signed gateway.
    warnings.filterwarnings("ignore", message="Unverified HTTPS request")
