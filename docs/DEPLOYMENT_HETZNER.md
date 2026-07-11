# Deploy to Hetzner with GitHub Actions

This project can deploy the Docker Compose stack to a Hetzner VPS whenever you push to `master`.

## 1. Prepare the server

Run these commands on a fresh Ubuntu Hetzner server:

```bash
sudo apt-get update
sudo apt-get install -y ca-certificates curl git rsync
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
sudo chmod a+r /etc/apt/keyrings/docker.asc

. /etc/os-release
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu ${VERSION_CODENAME} stable" | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null

sudo apt-get update
sudo apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
```

Create the deploy directory and either deploy as `root` or add your deploy user to the `docker` group:

```bash
sudo mkdir -p /opt/dataopsamler
sudo chown -R "$USER:$USER" /opt/dataopsamler
sudo usermod -aG docker "$USER"
```

Log out and back in after changing group membership.

Recommended firewall rules:

```bash
sudo ufw allow OpenSSH
sudo ufw allow 80/tcp
sudo ufw allow 443/tcp
sudo ufw enable
```

## 2. Add an SSH deploy key

On your local machine, create a key just for GitHub Actions:

```bash
ssh-keygen -t ed25519 -C "github-actions-dataopsamler" -f ./dataopsamler_deploy_key
```

Install the public key on the server:

```bash
ssh-copy-id -i ./dataopsamler_deploy_key.pub user@your-server-ip
```

Keep `dataopsamler_deploy_key` private. Its contents go into the `HETZNER_SSH_KEY` GitHub secret.

## 3. Configure GitHub secrets

In GitHub, open repository settings, then `Secrets and variables` > `Actions`, and add:

| Secret | Example | Notes |
| --- | --- | --- |
| `HETZNER_HOST` | `203.0.113.10` | Server IP or DNS name |
| `HETZNER_USER` | `deploy` | SSH user; must be able to run Docker |
| `HETZNER_PORT` | `22` | Optional; defaults to `22` |
| `HETZNER_SSH_KEY` | private key contents | Use the private key from step 2 |
| `DEPLOY_PATH` | `/opt/dataopsamler` | Optional; defaults to `/opt/dataopsamler` |
| `PRODUCTION_ENV` | multiline env file | Use `.env.example` as the template |

`PRODUCTION_ENV` should contain production values, for example:

```env
APP_NAME=IoT Platform API
SECRET_KEY=use-a-long-random-secret
API_KEY=use-a-long-random-device-api-key
ACCESS_TOKEN_EXPIRE_MINUTES=60
BIND_ADDR=0.0.0.0:8000
CORS_ORIGINS=https://your-domain.example
POSTGRES_PASSWORD=use-a-long-random-postgres-password
DATABASE_URL=postgresql://iot_user:use-a-long-random-postgres-password@postgres:5432/iot_platform
MONITORING_USER=admin
MONITORING_PASSWORD=use-a-long-random-monitoring-password
GRAFANA_USER=admin
GRAFANA_PASSWORD=use-a-long-random-grafana-password
RUST_LOG=info
DEBUG=false
```

Make sure `POSTGRES_PASSWORD` and the password inside `DATABASE_URL` are identical.

## 4. Deploy

Push to `master`:

```bash
git push origin master
```

The workflow in `.github/workflows/deploy.yml` will:

1. Connect to the Hetzner server over SSH.
2. Sync the repository to `DEPLOY_PATH`.
3. Write `PRODUCTION_ENV` to `.env` on the server.
4. Run `docker compose up -d --build --remove-orphans`.
5. Remove unused Docker images.

You can also start it manually from the GitHub Actions UI with `Run workflow`.

## 5. Verify the deployment

On the server:

```bash
cd /opt/dataopsamler
docker compose ps
docker compose logs -f gateway backend
```

From your machine:

```bash
curl -k https://your-domain.example/health
curl -k https://your-domain.example/api/v1/health
```

The gateway currently generates a self-signed TLS certificate inside the image. Browsers will warn about this until you mount a real certificate or put a TLS proxy such as Caddy, Traefik, or Certbot-managed NGINX in front of the stack.