"""IoT Platform Backend — FastAPI Application."""

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from app.api.v1.router import api_v1_router
from app.core.config import settings
from app.core.metrics import PrometheusMiddleware, metrics_response

app = FastAPI(
    title="IoT Platform API",
    description="Backend API for the electricity monitoring IoT platform",
    version="0.1.0",
    docs_url="/docs",
    redoc_url="/redoc",
)

# ── Prometheus metrics middleware (must be added before CORS) ─
app.add_middleware(PrometheusMiddleware)

# CORS — allow frontend origin
app.add_middleware(
    CORSMiddleware,
    allow_origins=settings.CORS_ORIGINS,
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Mount API v1 routes
app.include_router(api_v1_router, prefix="/api/v1")


@app.get("/")
async def root():
    return {"message": "IoT Platform API", "docs": "/docs"}


@app.get("/metrics", include_in_schema=False)
async def prometheus_metrics():
    """Prometheus scrape endpoint — not listed in OpenAPI docs."""
    return metrics_response()
