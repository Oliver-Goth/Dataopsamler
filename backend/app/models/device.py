"""Pydantic schemas for device data payloads."""

from typing import Optional
from pydantic import BaseModel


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
    et_current_neutral: Optional[float] = None
    et_run_hours: Optional[float] = None


class DeviceDataOut(DeviceDataIn):
    """Response returned after storing a device reading."""

    received_at: Optional[str] = None


class TokenResponse(BaseModel):
    """JWT token response."""

    access_token: str
    token_type: str = "bearer"
