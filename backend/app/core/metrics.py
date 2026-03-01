"""Prometheus metrics instrumentation for the FastAPI backend.

Exposes:
- http_requests_total           (Counter)   — total HTTP requests by method, endpoint, status
- http_request_duration_seconds (Histogram) — request latency distribution
- http_requests_in_progress     (Gauge)     — concurrent in-flight requests
- device_data_ingested_total    (Counter)   — device readings received (labelled by device_id)
"""

import time
from typing import Callable

from fastapi import Request, Response
from starlette.middleware.base import BaseHTTPMiddleware, RequestResponseEndpoint
from prometheus_client import (
    Counter,
    Gauge,
    Histogram,
    CollectorRegistry,
    generate_latest,
    CONTENT_TYPE_LATEST,
)

# ── Prometheus registry ──────────────────────────────────────
REGISTRY = CollectorRegistry()

# Re-use default registry so the /metrics endpoint picks up process_ collectors too
from prometheus_client import REGISTRY as DEFAULT_REGISTRY  # noqa: E402

HTTP_REQUESTS_TOTAL = Counter(
    "http_requests_total",
    "Total HTTP requests",
    ["method", "endpoint", "status"],
    registry=DEFAULT_REGISTRY,
)

HTTP_REQUEST_DURATION = Histogram(
    "http_request_duration_seconds",
    "HTTP request duration in seconds",
    ["method", "endpoint"],
    buckets=(0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10),
    registry=DEFAULT_REGISTRY,
)

HTTP_IN_PROGRESS = Gauge(
    "http_requests_in_progress",
    "HTTP requests currently being processed",
    ["method"],
    registry=DEFAULT_REGISTRY,
)

DEVICE_DATA_INGESTED = Counter(
    "device_data_ingested_total",
    "Number of device data readings ingested",
    ["device_id"],
    registry=DEFAULT_REGISTRY,
)


# ── Middleware ────────────────────────────────────────────────
class PrometheusMiddleware(BaseHTTPMiddleware):
    """Record request count, duration, and in-progress gauge."""

    async def dispatch(
        self, request: Request, call_next: RequestResponseEndpoint
    ) -> Response:
        method = request.method
        # Use the route path template when available, else raw path
        path = request.url.path

        HTTP_IN_PROGRESS.labels(method=method).inc()
        start = time.perf_counter()

        try:
            response = await call_next(request)
        except Exception:
            HTTP_REQUESTS_TOTAL.labels(
                method=method, endpoint=path, status="500"
            ).inc()
            raise
        finally:
            duration = time.perf_counter() - start
            HTTP_IN_PROGRESS.labels(method=method).dec()

        HTTP_REQUESTS_TOTAL.labels(
            method=method, endpoint=path, status=str(response.status_code)
        ).inc()
        HTTP_REQUEST_DURATION.labels(method=method, endpoint=path).observe(duration)

        return response


def metrics_response() -> Response:
    """Generate Prometheus text exposition for the /metrics endpoint."""
    body = generate_latest(DEFAULT_REGISTRY)
    return Response(content=body, media_type=CONTENT_TYPE_LATEST)
