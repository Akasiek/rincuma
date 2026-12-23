# syntax=docker/dockerfile:1

# Frontend assets: Vite writes them to public/build.
FROM node:24-slim AS assets
WORKDIR /app
RUN npm install -g pnpm@12
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
# The release tag, shown in the profile menu.
ARG VITE_APP_VERSION
RUN pnpm run build

# Release binary, with the migrations compiled in.
FROM rust:1-trixie AS server
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/rincuma-laravel /usr/local/bin/rincuma-laravel

# s6-overlay supervises the server and the scheduler in one container. The checksums are pinned
# here, so a replaced release fails the build. Update them together with the version.
FROM debian:trixie-slim AS s6
ARG S6_OVERLAY_VERSION=3.2.3.2
ARG TARGETARCH
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl xz-utils
WORKDIR /s6
COPY <<EOF SHA256SUMS
5379750ed30a84bbd2e2dd74847ba6b5bd29cd0b2e3ea2ec58049b57eb2eda12  s6-overlay-noarch.tar.xz
e6befcc96a437a3831386ecfc51808c5d3e939dc5fe3c02ae9284599e8aa2408  s6-overlay-x86_64.tar.xz
b17f17a82e7a515c682a91edaf2ffdabb73f891981b6c1fd712115693a2f8b4c  s6-overlay-aarch64.tar.xz
EOF
RUN set -e; \
    case "$TARGETARCH" in \
        amd64) arch=x86_64 ;; \
        arm64) arch=aarch64 ;; \
        *) echo "Unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    release="https://github.com/just-containers/s6-overlay/releases/download/v${S6_OVERLAY_VERSION}"; \
    mkdir root; \
    for tarball in s6-overlay-noarch.tar.xz "s6-overlay-${arch}.tar.xz"; do \
        curl -fsSLO "$release/$tarball"; \
        grep " $tarball\$" SHA256SUMS | sha256sum -c -; \
        tar -C root -Jxpf "$tarball"; \
    done

# Runtime: the binary plus the directories it reads while running.
FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 1000 rincuma \
    # s6-overlay runs as rincuma and needs a /run it can write.
    && chown rincuma /run
COPY --from=s6 /s6/root/ /
COPY docker/s6/ /etc/s6-overlay/
WORKDIR /app
COPY --from=server /usr/local/bin/rincuma-laravel ./rincuma-laravel
# laravel-vite-plugin turns off Vite's public directory, so the static files come from the context.
COPY public ./public
COPY --from=assets /app/public/build ./public/build
COPY resources/views ./resources/views
COPY --chown=rincuma storage ./storage
COPY --chmod=755 docker/healthcheck /usr/local/bin/rincuma-healthcheck
USER rincuma

# Sessions and cache live in Postgres, and logins last 30 days. Queued jobs run inline, so no worker is needed.
# s6: services see the container's environment, a failed init step stops the container, and a
# stopping scheduler gets time to finish a reminder send (the ntfy timeout is 10 seconds).
ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    SESSION_DRIVER=database \
    SESSION_LIFETIME=43200 \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync \
    S6_KEEP_ENV=1 \
    S6_BEHAVIOUR_IF_STAGE2_FAILS=2 \
    S6_SERVICES_GRACETIME=15000
EXPOSE 8000
# The start period covers the migrations that run before the server starts.
HEALTHCHECK --interval=10s --timeout=6s --start-period=60s --retries=5 CMD ["rincuma-healthcheck"]

# The init service creates APP_KEY when missing, runs pending migrations and creates the first
# admin; then the serve and schedule services start (docker/s6).
ENTRYPOINT ["/init"]
