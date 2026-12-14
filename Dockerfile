# syntax=docker/dockerfile:1

# Frontend assets: Vite writes them to public/build.
FROM node:24-slim AS assets
WORKDIR /app
RUN npm install -g pnpm@12
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN pnpm run build

# Release binary, with the migrations compiled in.
FROM rust:1-trixie AS server
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/rincuma-laravel /usr/local/bin/rincuma-laravel

# Runtime: the binary plus the directories it reads while running.
FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 1000 rincuma
WORKDIR /app
COPY --from=server /usr/local/bin/rincuma-laravel ./rincuma-laravel
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY --chown=rincuma storage ./storage
COPY --chmod=755 docker/entrypoint.sh ./entrypoint.sh
USER rincuma

# Sessions and cache live in Postgres, and logins last 30 days. Queued jobs run inline, so no worker is needed.
ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    SESSION_DRIVER=database \
    SESSION_LIFETIME=43200 \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync
EXPOSE 8000

# Creates APP_KEY when missing, runs pending migrations and creates the first admin before the server starts.
ENTRYPOINT ["./entrypoint.sh"]
