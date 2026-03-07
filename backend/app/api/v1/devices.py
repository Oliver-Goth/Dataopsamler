"""Device registration endpoints — code generation and device provisioning."""

import secrets
import uuid
from datetime import UTC, datetime, timedelta

from fastapi import APIRouter, Depends, HTTPException, status

from app.api.deps import get_current_user
from app.models.device import (
    DeviceRegisterRequest,
    DeviceRegisterResponse,
    GenerateCodeResponse,
)

router = APIRouter()

# ── In-memory stores (replace with database in production) ────

# registration_code -> { owner, created_at, expires_at, used }
_registration_codes: dict[str, dict] = {}

# device_id -> { device_secret, device_name, description, owner, registered_at }
_registered_devices: dict[str, dict] = {}


def _generate_code() -> str:
    """Generate a registration code like ABCD-1234-EFGH."""
    chars = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"  # no 0/O/1/I ambiguity
    seg = lambda: "".join(secrets.choice(chars) for _ in range(4))  # noqa: E731
    return f"{seg()}-{seg()}-{seg()}"


# ── Public accessor for other modules ─────────────────────────

def get_registered_device(device_id: str) -> dict | None:
    """Look up a registered device by ID. Returns None if unknown."""
    return _registered_devices.get(device_id)


# ══════════════════════════════════════════════════════════════
# POST /code — Dashboard user generates a temporary code
# ══════════════════════════════════════════════════════════════

@router.post("/code", response_model=GenerateCodeResponse)
async def generate_registration_code(
    user: str = Depends(get_current_user),
):
    """Generate a temporary registration code (valid 10 minutes).

    Requires JWT authentication (dashboard user).
    """
    code = _generate_code()
    now = datetime.now(UTC)
    _registration_codes[code] = {
        "owner": user,
        "created_at": now.isoformat(),
        "expires_at": (now + timedelta(minutes=10)).isoformat(),
        "used": False,
    }
    return GenerateCodeResponse(registration_code=code, expires_in_seconds=600)


# ══════════════════════════════════════════════════════════════
# POST /register — Installer sends code + device name
# ══════════════════════════════════════════════════════════════

@router.post("/register", response_model=DeviceRegisterResponse)
async def register_device(body: DeviceRegisterRequest):
    """Register a new device using a one-time registration code.

    This endpoint is **public** — called by the installer on the Pi.
    The registration code acts as proof that the owner approved this device.
    """
    code_data = _registration_codes.get(body.registration_code)

    if code_data is None:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail="Invalid registration code.",
        )

    if code_data["used"]:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail="Registration code has already been used.",
        )

    expires_at = datetime.fromisoformat(code_data["expires_at"])
    if datetime.now(UTC) > expires_at:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail="Registration code has expired.",
        )

    # Mark code as used
    code_data["used"] = True

    # Create device credentials
    device_id = str(uuid.uuid4())
    device_secret = secrets.token_urlsafe(48)

    _registered_devices[device_id] = {
        "device_secret": device_secret,
        "device_name": body.device_name,
        "description": body.device_description,
        "owner": code_data["owner"],
        "registered_at": datetime.now(UTC).isoformat(),
    }

    return DeviceRegisterResponse(device_id=device_id, device_secret=device_secret)
