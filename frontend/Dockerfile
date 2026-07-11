# ── Stage 1: Build the static bundle ───────────────────────────
FROM node:22-bookworm-slim AS builder

WORKDIR /app

# Install pnpm 9 (v11 introduced build-script blocking that breaks CI).
RUN npm install -g pnpm@9 --quiet

# Install dependencies first (cached layer).
COPY package.json pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile

# Copy sources and build.
COPY tsconfig.json vite.config.ts vite-env.d.ts index.html ./
COPY src ./src

# In production the dashboard is served by the gateway under the same origin,
# so the API base is a relative path. Override with --build-arg if needed.
ARG VITE_API_URL=/api/v1
ENV VITE_API_URL=${VITE_API_URL}

RUN pnpm run build

# ── Stage 2: Runtime — serve static files via nginx ────────────
FROM nginx:1.27-alpine

# Minimal site config: SPA fallback so client-side routes (/login, /devices/add)
# resolve to index.html, with cache headers tuned for hashed assets.
RUN rm /etc/nginx/conf.d/default.conf
COPY <<'EOF' /etc/nginx/conf.d/frontend.conf
server {
    listen 80;
    server_name _;
    root /usr/share/nginx/html;
    index index.html;

    # Proxy API calls to the backend so the SPA works when the frontend
    # container is hit directly (e.g. http://localhost:8080), without
    # depending on the TLS gateway.
    location /api/ {
        proxy_http_version 1.1;
        proxy_set_header Host              $host;
        proxy_set_header X-Real-IP         $remote_addr;
        proxy_set_header X-Forwarded-For   $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header Connection        "";
        proxy_pass http://backend:8000;
    }

    # Hashed assets: cache aggressively.
    location /assets/ {
        access_log off;
        expires 1y;
        add_header Cache-Control "public, immutable";
        try_files $uri =404;
    }

    # SPA routes fall back to index.html.
    location / {
        try_files $uri $uri/ /index.html;
    }
}
EOF

COPY --from=builder /app/dist /usr/share/nginx/html

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=5s --retries=3 \
    CMD wget --spider -q http://127.0.0.1/ || exit 1
