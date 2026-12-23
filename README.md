# Rincuma

Self-hostable to-do list application, built on [Laravel for Rust](https://laravel.com/rust/docs), Inertia and Vue.

## Name definition

rincuma
Q. noun. task, charge, mission

[Source - Parf Edhellen](https://www.elfdict.com/wt/526035)

## Self-hosting with Docker Compose

`compose.yaml` runs the app and Postgres. Each start runs pending migrations before the server starts, and s6-overlay keeps the server and the task reminder scheduler running in the app container.

1. Download the configuration into a dedicated directory:

    ```bash
    mkdir -p rincuma
    cd rincuma
    wget -O compose.yaml https://raw.githubusercontent.com/Akasiek/rincuma/main/compose.yaml
    ```

2. Create `.env` next to `compose.yaml`:

    ```ini
    DB_PASSWORD=a-long-random-password
    ADMIN_EMAIL=you@example.com
    ADMIN_PASSWORD=a-long-random-password
    # REGISTRATION_ENABLED=true
    # APP_URL=https://rincuma.example.com
    # TRUSTED_HOSTS=rincuma.lan,192.168.1.10
    # APP_PORT=8000
    ```

    `APP_URL` defaults to `http://localhost:8000`. The app answers only requests for that host (and its subdomains), and others get a `400`, so behind a reverse proxy set it to the public address. To also reach it by another name, like a LAN address, list the extra hosts in `TRUSTED_HOSTS`, separated by commas. `APP_URL`'s host stays allowed.

    The "Open" and "Complete" buttons in ntfy reminders link to `APP_URL`, so they work only on devices that can reach that address.

    On start, while there are no users yet, the app creates an admin from `ADMIN_EMAIL` and `ADMIN_PASSWORD`. Once any user exists, it skips them, so you may remove them afterwards. Registration at `/register` is closed unless `REGISTRATION_ENABLED=true`; the first registered account also becomes an admin.

3. Start it:

    ```bash
    docker compose up -d
    ```

On first start the app generates `APP_KEY` and saves it to `storage/app/.app_key` in the `storage` volume. It encrypts cookies and sessions, so back the volume up. If the key is lost, everyone has to log in again. To use your own key, set `APP_KEY` in the `app` service's `environment`.

The database connection comes from `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME` and `DB_PASSWORD` (`src/config/database.rs`). A full `DATABASE_URL`, when set, takes priority.

The app listens on `APP_PORT` (8000 by default) over plain HTTP, and the container's health check calls `/up`. Put a reverse proxy with HTTPS in front of it, such as Caddy or nginx. The app trusts `X-Forwarded-*` headers only from private networks (`src/app.rs`), so a proxy on the same host or Docker network works without changes.

Sessions and cache are stored in Postgres, logins last 30 days, and queued jobs run inline. The `Dockerfile` sets these defaults.

### Moving sessions and cache to Redis

For more traffic, keep sessions and cache in Valkey (a Redis fork). The `redis` feature is already enabled in `Cargo.toml`.

1. Add a service to `compose.yaml`:

    ```yaml
        valkey:
            image: 'valkey/valkey:alpine'
            restart: unless-stopped
            volumes:
                - valkey:/data
    ```

    Also add `valkey:` under `volumes:` at the bottom of the file.

2. Point the app at it, in the `app` service's `environment`:

    ```yaml
                REDIS_URL: 'redis://valkey:6379'
                SESSION_DRIVER: redis
                CACHE_STORE: redis
    ```

3. Restart: `docker compose up -d`. Existing sessions stay in Postgres, so users log in once more.

To move queued jobs as well, set `QUEUE_CONNECTION: redis` and add a worker: a second service with the same `image` and `environment`, and `command: ['./rincuma-laravel', 'queue:work']`.

## Development

Copy `.env.example` to `.env`, which opens registration for local use. Start Postgres (port 5433), run the migrations and start the server, queue worker, scheduler and Vite:

```bash
docker compose -f compose-dev.yaml up -d pgsql
laravel migrate
pnpm dev
```

To run everything in Docker instead:

```bash
docker compose -f compose-dev.yaml up -d
```

Tests need the same Postgres: `cargo test`.
