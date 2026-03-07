"""Shared dependencies for API routes (auth, DB sessions, etc.)."""

from fastapi import Depends, Header, HTTPException, status
from fastapi.security import OAuth2PasswordBearer

from app.core.config import settings
from app.core.security import verify_token

oauth2_scheme = OAuth2PasswordBearer(tokenUrl="/api/v1/auth/token")


async def verify_api_key(x_api_key: str = Header(...)) -> str:
    """Validate device API key from X-API-Key header."""
    if x_api_key != settings.API_KEY:
        raise HTTPException(
            status_code=status.HTTP_403_FORBIDDEN,
            detail="Invalid API key",
        )
    return x_api_key


async def get_current_user(token: str = Depends(oauth2_scheme)) -> str:
    """Validate JWT token and return the subject (username)."""
    token_data = verify_token(token)
    if token_data is None or token_data.sub is None:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid or expired token",
            headers={"WWW-Authenticate": "Bearer"},
        )
    return token_data.sub


async def verify_device_token(token: str = Depends(oauth2_scheme)) -> str:
    """Validate JWT token and return the device_id.

    Device tokens have subject in the format ``device:<uuid>``.
    """
    token_data = verify_token(token)
    if token_data is None or token_data.sub is None:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid or expired token",
            headers={"WWW-Authenticate": "Bearer"},
        )
    if not token_data.sub.startswith("device:"):
        raise HTTPException(
            status_code=status.HTTP_403_FORBIDDEN,
            detail="Token is not a device token",
        )
    return token_data.sub.removeprefix("device:")
