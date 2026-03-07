"""Authentication endpoints — JWT token issuance for users and devices."""

from fastapi import APIRouter, Depends, HTTPException, status
from fastapi.security import OAuth2PasswordRequestForm

from app.core.security import create_access_token
from app.models.device import DeviceTokenRequest, TokenResponse

router = APIRouter()

# Placeholder user store — replace with database lookup in production
DEMO_USERS = {
    "admin": "changeme",
}


@router.post("/token", response_model=TokenResponse)
async def login(form_data: OAuth2PasswordRequestForm = Depends()):
    """Issue a JWT access token for valid credentials."""
    password = DEMO_USERS.get(form_data.username)
    if password is None or password != form_data.password:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Incorrect username or password",
            headers={"WWW-Authenticate": "Bearer"},
        )
    access_token = create_access_token(subject=form_data.username)
    return TokenResponse(access_token=access_token, token_type="bearer")


@router.post("/device", response_model=TokenResponse)
async def device_login(body: DeviceTokenRequest):
    """Issue a JWT access token for a registered device.

    The device authenticates with its device_id + device_secret
    (received during registration). Returns a short-lived JWT
    for the /device/* data endpoints.
    """
    # Lazy import to avoid circular dependency
    from app.api.v1.devices import get_registered_device

    device = get_registered_device(body.device_id)
    if device is None or device["device_secret"] != body.device_secret:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid device credentials",
        )
    access_token = create_access_token(subject=f"device:{body.device_id}")
    return TokenResponse(access_token=access_token, token_type="bearer")
