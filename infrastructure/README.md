# Infrastructure

Deployment configurations for the IoT Platform.

## Contents

| Directory | Purpose                                 |
| --------- | --------------------------------------- |
| `docker/` | Additional Dockerfiles (frontend, etc.) |
| `nginx/`  | Reverse proxy configuration             |
| `k8s/`    | Kubernetes manifests (optional)         |

## Docker Compose

The root `docker-compose.yml` orchestrates all services:

```bash
# Start all services
docker-compose up -d

# View logs
docker-compose logs -f

# Stop
docker-compose down
```

## Services

| Service    | Port   | Description              |
| ---------- | ------ | ------------------------ |
| `backend`  | 8000   | FastAPI API server       |
| `postgres` | 5432   | PostgreSQL database      |
| `nginx`    | 80/443 | Reverse proxy (optional) |

## Production Deployment

For production:

1. Update `.env` with production secrets
2. Enable TLS in nginx config
3. Use `docker-compose -f docker-compose.yml -f docker-compose.prod.yml up -d`
