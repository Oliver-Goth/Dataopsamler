"""Pydantic schemas for device data payloads and registration."""

from pydantic import BaseModel, Field


# ── Device data (meter readings) ─────────────────────────────

class DeviceDataIn(BaseModel):
    """Payload received from a device."""

    device_id: str
    timestamp: str
    total_energy: float
    power: float
    apparent_power: float
    reactive_power: float
    voltage_ln: float
    voltage_ll: float
    power_factor: float
    frequency: float
    phase_sequence: int
    voltage_l1_l2: float
    voltage_l2_l3: float
    voltage_l3_l1: float
    phase_l1_voltage: float
    phase_l1_current: float
    et_current_neutral: float | None = None
    et_run_hours: float | None = None


class DeviceDataOut(DeviceDataIn):
    """Response returned after storing a device reading."""

    received_at: str | None = None


# ── Auth ──────────────────────────────────────────────────────

class TokenResponse(BaseModel):
    """JWT token response."""

    access_token: str
    token_type: str = "bearer"


# ── Device registration ──────────────────────────────────────

class GenerateCodeResponse(BaseModel):
    """Returned when the dashboard user requests a registration code."""

    registration_code: str
    expires_in_seconds: int = 600


class DeviceRegisterRequest(BaseModel):
    """Sent by the installer to register a new device."""

    registration_code: str = Field(..., pattern=r"^[A-Z0-9]{4}-[A-Z0-9]{4}-[A-Z0-9]{4}$")
    device_name: str = Field(..., min_length=1, max_length=128)
    device_description: str = Field("", max_length=256)


class DeviceRegisterResponse(BaseModel):
    """Returned after successful device registration."""

    device_id: str
    device_secret: str


class DeviceTokenRequest(BaseModel):
    """Sent by the device runtime to authenticate."""

    device_id: str
    device_secret: str
