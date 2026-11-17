# ── Stage 1: Build ─────────────────────────────────────────────
FROM rust:1.88-bookworm AS builder

WORKDIR /app

# Cache dependencies by copying manifests first.
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "" > src/lib.rs \
    && cargo build --release 2>/dev/null || true \
    && rm -rf src \
    && rm -rf target/release/.fingerprint/dataopsamler* \
    target/release/deps/dataopsamler* \
    target/release/deps/libdataopsamler* \
    target/release/dataopsamler-backend

# Copy real source and build.
COPY src ./src
COPY db ./db
RUN cargo build --release

# ── Stage 2: Runtime ──────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/dataopsamler-backend /usr/local/bin/backend

# SQL init scripts (mounted into postgres, but kept here for reference).
COPY db/ /app/db/

ENV BIND_ADDR=0.0.0.0:8000
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -f http://localhost:8000/api/v1/health || exit 1

CMD ["backend"]
