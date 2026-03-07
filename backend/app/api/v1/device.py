"""Device data endpoints — receive and query meter readings."""

from datetime import datetime

from fastapi import APIRouter, Depends, Query

from app.api.deps import get_current_user, verify_api_key
from app.core.metrics import DEVICE_DATA_INGESTED
from app.models.device import DeviceDataIn, DeviceDataOut

router = APIRouter()

# In-memory store (replace with database in production)
_readings: list[dict] = []


@router.post("/data", response_model=DeviceDataOut, status_code=201)
async def receive_device_data(
    payload: DeviceDataIn,
    _api_key: str = Depends(verify_api_key),
):
    """Receive a reading from a device. Authenticated via API key."""
    record = payload.model_dump()
    record["received_at"] = datetime.utcnow().isoformat()
    _readings.append(record)

    # Track ingestion in Prometheus
    DEVICE_DATA_INGESTED.labels(device_id=payload.device_id).inc()

    return DeviceDataOut(**record)


@router.get("/data", response_model=list[DeviceDataOut])
async def get_device_data(
    device_id: str | None = Query(None, description="Filter by device ID"),
    limit: int = Query(50, ge=1, le=500),
    _user: str = Depends(get_current_user),
):
    """Query stored device readings. Authenticated via JWT."""
    results = _readings
    if device_id:
        results = [r for r in results if r.get("device_id") == device_id]
    return results[-limit:]
