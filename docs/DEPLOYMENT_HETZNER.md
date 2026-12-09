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

For host verification, get the server's SSH host-key fingerprints directly from
the server console (not from the network):

```bash
sudo ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub
```

From a trusted workstation run `ssh-keyscan -p <port> -t ed25519 <host>`, save
its output, and verify its fingerprint with `ssh-keygen -lf <saved-file>` against
the console fingerprint. Put the **verified full keyscan line** into the
`HETZNER_KNOWN_HOSTS` GitHub secret. If the SSH port is not 22, preserve the
`[host]:port` format from keyscan. Repeat this verification if the host key changes.

## 3. Configure GitHub secrets

In GitHub, open repository settings, then `Secrets and variables` > `Actions`, and add:

| Secret | Example | Notes |
| --- | --- | --- |
| `HETZNER_HOST` | `203.0.113.10` | Server IP or DNS name |
| `HETZNER_USER` | `deploy` | SSH user; must be able to run Docker |
| `HETZNER_PORT` | `22` | Optional; defaults to `22` |
| `HETZNER_SSH_KEY` | private key contents | Use the private key from step 2 |
| `HETZNER_KNOWN_HOSTS` | verified SSH host key | Use the verified keyscan line from step 2 |
| `DEPLOY_PATH` | `/opt/dataopsamler` | Optional; defaults to `/opt/dataopsamler` |
| `PRODUCTION_ENV` | multiline env file | Supply the private configuration below |

`PRODUCTION_ENV` should contain production values, for example:

```env
APP_NAME=IoT Platform API
SECRET_KEY=use-a-long-random-secret
API_KEY=use-a-long-random-device-api-key
ACCESS_TOKEN_EXPIRE_MINUTES=60
BIND_ADDR=0.0.0.0:8000
CORS_ORIGINS=https://your-domain.example
POSTGRES_PASSWORD=use-a-long-random-hex-value
MONITORING_USER=choose-a-monitoring-username
MONITORING_PASSWORD=use-a-long-random-monitoring-password
GRAFANA_USER=choose-a-grafana-username
GRAFANA_PASSWORD=use-a-long-random-grafana-password
TLS_CERT_DIR=/etc/dataopsamler/tls
RUST_LOG=info
DEBUG=false
```

Set every credential to a unique, strong value. Use a random hexadecimal value
for `POSTGRES_PASSWORD`: Compose inserts it into a PostgreSQL connection URL.
Compose overrides any `DATABASE_URL` provided in the environment.

## 4. Install a trusted certificate

Point a domain name at the server and obtain a trusted certificate for that
domain. For example, install Certbot and use its standalone HTTP challenge
(port 80 must be reachable and free; stop an existing gateway first):

```bash
sudo certbot certonly --standalone -d your-domain.example
sudo install -d -m 700 /etc/dataopsamler/tls
sudo install -m 644 /etc/letsencrypt/live/your-domain.example/fullchain.pem /etc/dataopsamler/tls/server.crt
sudo install -m 600 /etc/letsencrypt/live/your-domain.example/privkey.pem /etc/dataopsamler/tls/server.key
```

Keep the private key outside the repository. `TLS_CERT_DIR` must be the absolute
path to this directory on the Docker host. The gateway fails to start without
the mounted certificate and key. Use the certificate's domain name in the
dashboard and on devices, not an IP address.

Certbot renewal does not automatically update these copies. Configure a
renewal deploy hook to copy the renewed files to these same paths and run
`docker compose exec -T gateway nginx -s reload` from the deployment directory.
The standalone renewal challenge also needs port 80 free; arrange appropriate
pre/post hooks or use a DNS challenge. Monitor certificate expiry and verify
renewal works before relying on it.

## 5. Deploy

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

## 6. Verify the deployment

On the server:

```bash
cd /opt/dataopsamler
docker compose ps
docker compose logs -f gateway backend
```

From your machine:

```bash
curl -f https://your-domain.example/health
curl -f https://your-domain.example/api/v1/health
```

## Dashboard administrator

No dashboard administrator is created automatically. After the database and
backend have started, run this from the Compose directory on the server:

```bash
bash backend/set-admin.sh
```

Enter the username and the new password twice when prompted; input is hidden.
The password must be 16–72 UTF-8 bytes. The script creates the account or
resets and reactivates the named existing account, granting it the admin role.
Run it again to rotate that account's password. The script requires Bash,
`base64`, and Docker Compose, and sends the password over standard input to
PostgreSQL; do not enable SQL statement logging while using it.

Dashboard login now checks active users in PostgreSQL. There is no in-memory
fallback, and passwords shorter than 16 or longer than 72 bytes are rejected.
On an existing installation, reset any old seeded account immediately; changing
the seed file does not change existing database rows. Previously issued JWTs
remain valid until expiry: rotate `SECRET_KEY` and restart the backend to
invalidate them sooner.

## Monitoring credentials

Set `MONITORING_USER`, `MONITORING_PASSWORD`, `GRAFANA_USER`, and
`GRAFANA_PASSWORD` in the private `.env` and, for GitHub deployments, update
`PRODUCTION_ENV` as well. Monitoring credentials are generated at gateway
startup; recreate the gateway after changing them:

```bash
docker compose up -d --force-recreate gateway
```

The monitoring password must be at most 72 bytes and contain no newline. The gateway credentials protect
both monitoring routes; Grafana also has its own login. Grafana's environment
credentials initialize a **new** data volume only. For an existing Grafana
installation, change the administrator password in Grafana itself as well.
Compose does not publish Grafana, PostgreSQL, or the frontend directly.

For an existing PostgreSQL volume, changing `POSTGRES_PASSWORD` in `.env` does
not rotate the database role's password. Change the role password in PostgreSQL
and update `.env` and `PRODUCTION_ENV` together. For example, on the server:

```bash
docker compose exec postgres psql -U iot_user -d iot_platform
```

In the `psql` prompt, run `\password iot_user` and enter a new random
hexadecimal password when prompted, then `\q`. Immediately update the server
`.env` and `PRODUCTION_ENV` to match and run `docker compose up -d` to recreate
the affected services. Plan for a short interruption.

Rotate any credentials that were previously published; removing them from the
current files does not remove them from Git history. Rotate `API_KEY` on every
device as well as in `PRODUCTION_ENV`. Changing `SECRET_KEY` invalidates
existing JWTs when the backend restarts.