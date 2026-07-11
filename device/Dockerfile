# ── Stage 1: Build ─────────────────────────────────────────────
FROM rust:1.88-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libudev-dev \
    && rm -rf /var/lib/apt/lists/*

# Cache deps.
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release 2>/dev/null || true \
    && rm -rf src \
    && rm -rf target/release/.fingerprint/electricity_reader* \
        target/release/deps/electricity_reader* \
        target/release/electricity_reader

# Real build.
COPY src ./src
RUN cargo build --release

# ── Stage 2: Runtime ──────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates libudev1 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/electricity_reader /usr/local/bin/electricity_reader

# Default to TEST_MODE inside containers (no RS485 hardware available).
# Override at runtime by setting TEST_MODE="" and mounting a real serial device.
ENV TEST_MODE=1 \
    RUST_LOG=info \
    READING_INTERVAL=5

CMD ["electricity_reader"]
