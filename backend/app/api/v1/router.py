"""API v1 router — aggregates all v1 endpoint routers."""

from fastapi import APIRouter

from app.api.v1.auth import router as auth_router
from app.api.v1.device import router as device_router
from app.api.v1.devices import router as devices_router

api_v1_router = APIRouter()

api_v1_router.include_router(device_router, prefix="/device", tags=["device"])
api_v1_router.include_router(devices_router, prefix="/devices", tags=["devices"])
api_v1_router.include_router(auth_router, prefix="/auth", tags=["auth"])


@api_v1_router.get("/health", tags=["health"])
async def health_check():
    return {"status": "ok"}
