"""Authentication endpoints — JWT token issuance."""

from fastapi import APIRouter, HTTPException, status
from fastapi.security import OAuth2PasswordRequestForm
from fastapi import Depends

from app.core.security import create_access_token
from app.models.device import TokenResponse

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
