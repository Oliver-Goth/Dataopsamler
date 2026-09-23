# ──────────────────────────────────────────────────────
# Gateway — Production-grade NGINX reverse proxy
# ──────────────────────────────────────────────────────
FROM nginx:1.25-alpine

# Install openssl + apache2-utils (htpasswd)
RUN apk add --no-cache openssl apache2-utils

# Create htpasswd for monitoring basic-auth (defaults: admin / monitoring)
ARG MONITORING_USER=admin
ARG MONITORING_PASSWORD=monitoring
RUN htpasswd -cb /etc/nginx/.htpasswd "${MONITORING_USER}" "${MONITORING_PASSWORD}"

# Generate self-signed TLS cert for development
# In production, mount real certs via volumes or use cert-manager.
RUN mkdir -p /etc/nginx/certs && \
    openssl req -x509 -nodes -days 3650 \
    -newkey rsa:2048 \
    -keyout /etc/nginx/certs/server.key \
    -out    /etc/nginx/certs/server.crt \
    -subj   "/CN=iot-gateway/O=IoTPlatform/C=DK"

# Copy NGINX config (replaces default)
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Public installer assets copied in by the deploy workflow.
RUN mkdir -p /usr/share/nginx/html/downloads
COPY downloads/ /usr/share/nginx/html/downloads/

# The base nginx image has a default server block in the main nginx.conf.
# We need it removed so only our config in conf.d/ is active.
RUN sed -i '/server {/,/}/d' /etc/nginx/nginx.conf 2>/dev/null || true

# Expose HTTPS (and HTTP for redirect)
EXPOSE 80 443

# Health check
HEALTHCHECK --interval=15s --timeout=5s --start-period=5s --retries=3 \
    CMD wget --no-check-certificate -qO- https://127.0.0.1/health || exit 1

CMD ["nginx", "-g", "daemon off;"]
