# ──────────────────────────────────────────────────────
# Gateway — Production-grade NGINX reverse proxy
# ──────────────────────────────────────────────────────
FROM nginx:1.25-alpine

# Install openssl + apache2-utils (htpasswd)
RUN apk add --no-cache openssl apache2-utils

# Generate monitoring credentials at container startup, not during the build.
COPY monitoring-auth.sh /docker-entrypoint.d/40-monitoring-auth.sh
RUN chmod +x /docker-entrypoint.d/40-monitoring-auth.sh

RUN mkdir -p /etc/nginx/certs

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
