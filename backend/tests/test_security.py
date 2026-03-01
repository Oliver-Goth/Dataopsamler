"""Unit tests for JWT token creation and verification.

Covers:
- Token creation with default and custom expiration
- Token verification (valid, expired, tampered)
- Token subject extraction
"""

import pytest
from datetime import timedelta

from app.core.security import create_access_token, verify_token


class TestCreateAccessToken:
    """Tests for create_access_token()."""

    @pytest.mark.unit
    def test_creates_token_string(self):
        token = create_access_token(subject="device-001")
        assert isinstance(token, str)
        assert len(token) > 20  # JWTs are long

    @pytest.mark.unit
    def test_token_contains_subject(self):
        token = create_access_token(subject="user@example.com")
        data = verify_token(token)
        assert data is not None
        assert data.sub == "user@example.com"

    @pytest.mark.unit
    def test_custom_expiration(self):
        token = create_access_token(
            subject="short-lived", expires_delta=timedelta(seconds=5)
        )
        data = verify_token(token)
        assert data is not None
        assert data.sub == "short-lived"


class TestVerifyToken:
    """Tests for verify_token()."""

    @pytest.mark.unit
    def test_valid_token(self):
        token = create_access_token(subject="admin")
        data = verify_token(token)
        assert data is not None
        assert data.sub == "admin"

    @pytest.mark.unit
    def test_invalid_token(self):
        result = verify_token("this.is.not.a.valid.jwt")
        assert result is None

    @pytest.mark.unit
    def test_empty_string(self):
        result = verify_token("")
        assert result is None

    @pytest.mark.unit
    def test_expired_token(self):
        token = create_access_token(
            subject="expired-user", expires_delta=timedelta(seconds=-10)
        )
        result = verify_token(token)
        assert result is None

    @pytest.mark.unit
    def test_tampered_token(self):
        token = create_access_token(subject="admin")
        # Flip a character in the signature part
        parts = token.rsplit(".", 1)
        tampered = parts[0] + "." + parts[1][::-1]
        result = verify_token(tampered)
        assert result is None
