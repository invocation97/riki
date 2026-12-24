# Self-hosting Riki

Riki runs on one server you control: a single Rust binary plus PostgreSQL. This guide covers running it with Docker Compose, which most teams should use, and running the binary directly under systemd.

- [What you need](#what-you-need)
- [Running Riki with Docker Compose](#running-riki-with-docker-compose)
- [Using your own reverse proxy](#using-your-own-reverse-proxy)
- [Configuration](#configuration)
- [Email](#email)
- [Backups](#backups)
- [Upgrading](#upgrading)
- [Running without Docker](#running-without-docker)
- [Troubleshooting](#troubleshooting)

## What you need

- A Linux server with Docker and the Compose plugin. One CPU and 1 GB of memory is enough for a team.
- A domain name pointing at the server, such as `riki.example.com`, with ports 80 and 443 open, so Riki can be served over HTTPS.

Riki keeps everything in PostgreSQL. It stores no files on disk and needs no Redis.

> [!IMPORTANT]
> Serve Riki over HTTPS. It holds your team's secrets, and its session cookies are only marked secure when `APP_URL` starts with `https://`.

## Running Riki with Docker Compose

The [`deploy/`](../deploy) folder holds a Compose file that runs four containers from the same image:

| Service | Runs |
| --- | --- |
| `db` | PostgreSQL 18, with its data in the `db` volume |
| `app` | The web server. It runs any pending migrations before it starts. |
| `worker` | The queue worker, which sends invitation emails |
| `scheduler` | The scheduler, which empties pages from the trash after 30 days |

With the `https` profile, a fifth container runs [Caddy](https://caddyserver.com) in front of the app and gets a certificate from Let's Encrypt.

### 1. Get the deploy files

```shell
git clone https://github.com/invocation97/riki.git
cd riki/deploy
cp .env.example .env
```

### 2. Fill in `.env`

Generate the application key:

```shell
docker compose run --rm --no-deps app riki key:generate --show
```

It prints a line starting with `base64:`. Then set these in `.env`:

| Setting | Value |
| --- | --- |
| `APP_KEY` | The whole line you just generated, including `base64:` |
| `APP_URL` | The address people will open, such as `https://riki.example.com` |
| `RIKI_DOMAIN` | The same domain without `https://`, for Caddy's certificate |
| `DB_PASSWORD` | A long random password, such as the output of `openssl rand -hex 24` |

> [!WARNING]
> **Back up `APP_KEY` now, somewhere other than the server and away from your database backups.** Riki encrypts every secret with it. If you lose it, no one can read any secret again. Anyone who has both the key and a database backup can read them all.

### 3. Start Riki

```shell
docker compose --profile https up -d
```

The first start pulls the images and creates the database. Follow along with `docker compose logs -f app` until the server reports that it's listening.

### 4. Create the administrator

Open your `APP_URL`. Riki shows a one-time setup page: create the administrator account, then set up two-factor authentication with an authenticator app. Save the recovery codes it shows you.

> [!CAUTION]
> Until the administrator exists, anyone who can reach the setup page can create it. Do this right after the first start, or keep the server unreachable from the internet until you have.

The setup page disappears once any account exists. Invite the rest of your team from **Team**.

## Using your own reverse proxy

If the server already runs nginx, Traefik or another proxy, leave out the `https` profile:

```shell
docker compose up -d
```

The app then listens on `127.0.0.1:8000` (change it with `RIKI_PORT`). Point your proxy at it and pass on the visitor's address and the original scheme. For nginx:

```nginx
server {
    listen 443 ssl;
    server_name riki.example.com;
    # ssl_certificate ...

    location / {
        proxy_pass http://127.0.0.1:8000;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-Host $host;
    }
}
```

Keep `TRUSTED_PROXIES=*` in `.env`, so the audit log and the login rate limits see each visitor's address instead of the proxy's. That's safe while the app is only reachable through your proxy. If the app is reachable some other way, list your proxy's addresses or networks instead, such as `TRUSTED_PROXIES=10.0.0.0/8`.

Riki closes a connection that sits idle for 75 seconds. If your proxy keeps idle connections to Riki open longer, as Traefik does by default (90 seconds), it can reuse one Riki already closed and answer with a `502`. Lower the proxy's upstream idle timeout below 75 seconds, or raise Riki's with `SERVER_IDLE_TIMEOUT` in `.env` (in seconds) above the proxy's. The nginx example above opens a new connection for each request, so it isn't affected.

## Configuration

Riki reads its settings from the environment. With Docker Compose, they live in `deploy/.env`. After changing them, run `docker compose up -d` again (with `--profile https` if you use it) to restart the containers with the new settings.

| Setting | Purpose | Default |
| --- | --- | --- |
| `APP_KEY` | Encrypts secrets and sessions. Required. | |
| `APP_URL` | The address Riki is served at, used in links and emails. Required. | |
| `APP_NAME` | The name in the sidebar, in emails and in authenticator apps | `Riki` |
| `DB_PASSWORD` | The PostgreSQL password, with Docker Compose | |
| `DATABASE_URL` | The PostgreSQL connection, without Docker Compose | |
| `TRUSTED_PROXIES` | The proxies in front of Riki, as addresses, networks or `*` | none |
| `MAIL_MAILER` | `log` or `resend`. See [Email](#email). | `log` |
| `MAIL_FROM_ADDRESS` | The sender of invitation emails | |
| `RESEND_API_KEY` | Your Resend API key, with `MAIL_MAILER=resend` | |
| `MAIL_LOGO_URL` | The logo at the top of emails | none, so the name shows |
| `LOG_LEVEL` | `error`, `warn`, `info` or `debug` | `info` |
| `RIKI_IMAGE` | The image Compose runs, to pin a version | `ghcr.io/invocation97/riki:latest` |
| `RIKI_PORT` | Where the app listens on the server | `127.0.0.1:8000` |
| `RIKI_DOMAIN` | The domain Caddy gets a certificate for | |

## Email

Riki only sends one kind of email: invitations. You don't need email at all. With the default `MAIL_MAILER=log`, nothing is sent, and you copy each invitation link from **Team** and pass it on yourself.

The `log` mailer writes each invitation to the worker's log, link included, and a link lets whoever holds it join until it's used or expires. Keep your logs as private as the server.

To send invitations, create an account with [Resend](https://resend.com), verify your domain there, and set:

```ini
MAIL_MAILER=resend
RESEND_API_KEY=re_...
MAIL_FROM_ADDRESS=riki@example.com
```

Riki doesn't support SMTP yet.

## Backups

A backup is a database dump. Riki keeps nothing else on disk. Dump the database while Riki runs:

```shell
docker compose exec -T db pg_dump -U riki -Fc riki > riki-$(date +%F).dump
```

Run it daily, for example from cron, and copy the dumps off the server. A dump is useless without `APP_KEY`, and anyone holding both can read every secret, so store them apart.

To restore a dump into a fresh installation, start only the database, load the dump, then start the rest:

```shell
docker compose up -d --wait db
docker compose exec -T db pg_restore -U riki -d riki --clean --if-exists --no-owner < riki-2026-12-01.dump
docker compose --profile https up -d
```

Use the same `APP_KEY` as the installation the dump came from.

## Upgrading

Back up first: migrations only go forward, so a backup is the way back.

```shell
docker compose exec -T db pg_dump -U riki -Fc riki > riki-before-upgrade.dump
docker compose --profile https pull
docker compose --profile https up -d
```

The app container runs the new version's migrations before it starts serving. To choose when you upgrade, pin a version in `.env`, such as `RIKI_IMAGE=ghcr.io/invocation97/riki:0.2`, and change it when you're ready.

## Running without Docker

Riki is one binary plus three directories it reads at runtime. To build it you need Rust 1.99 or later and Node.js 22.18 or later:

```shell
cargo build --release
npm ci && npm run build
```

Copy these to the server, for example under `/srv/riki`:

- `target/release/riki`
- `public/`, which now includes the built assets in `public/build/`
- `resources/views/`
- `storage/`, which must be writable by the user Riki runs as

Riki needs PostgreSQL 14 or later. The database user must be allowed to create the `pg_trgm` extension, or an administrator must create it first with `CREATE EXTENSION pg_trgm;` in Riki's database.

Put the settings from [Configuration](#configuration) in `/srv/riki/.env`, with these as well:

```ini
APP_ENV=production
APP_DEBUG=false
DATABASE_URL=postgres://riki:password@127.0.0.1:5432/riki
SERVER_HOST=127.0.0.1
SERVER_PORT=8000
```

Run the migrations on each deploy, before starting the new version:

```shell
cd /srv/riki && ./riki migrate --force
```

Then run the server and the queue worker under systemd. `/etc/systemd/system/riki.service`:

```ini
[Unit]
Description=Riki
After=network.target postgresql.service

[Service]
User=riki
WorkingDirectory=/srv/riki
ExecStart=/srv/riki/riki
Restart=always

[Install]
WantedBy=multi-user.target
```

`/etc/systemd/system/riki-worker.service` is the same, with `Description=Riki queue worker` and `ExecStart=/srv/riki/riki queue:work`.

For the scheduler, add a cron entry for the `riki` user:

```shell
* * * * * cd /srv/riki && ./riki schedule:run >> /dev/null 2>&1
```

Enable both services with `systemctl enable --now riki riki-worker`, and restart them after each upgrade.

## Troubleshooting

**Riki won't start, and the log says `APP_KEY isn't a valid key`.** The key has to be the whole line `riki key:generate --show` prints, starting with `base64:`. A random string from elsewhere, such as `openssl rand`, won't work. If Riki has already stored secrets, put back the key it had: a new key can't read them.

**Logging in loops back to the login page.** `APP_URL` starts with `https://` but you opened Riki over plain HTTP, so the browser dropped the secure session cookie. Open the `https://` address, or check that your proxy passes `X-Forwarded-Proto`.

**The audit log shows the same address for everyone.** Riki doesn't trust your proxy. Set `TRUSTED_PROXIES`.

**A migration fails with "permission denied to create extension pg_trgm".** Your database user can't create extensions. Ask an administrator to run `CREATE EXTENSION pg_trgm;` in Riki's database, then start Riki again.

**Checking that Riki is up.** `/up` answers `200` once the server has started. With Docker Compose, `docker compose ps` shows each container's health, and `docker compose logs app worker` shows their logs.
