FROM rust:1-trixie

ARG WWWUSER=1000
ARG WWWGROUP=1000
ARG NODE_VERSION=24

WORKDIR /var/www/html

ENV DEBIAN_FRONTEND=noninteractive
ENV TZ=UTC
ENV LANG=C.UTF-8

RUN mkdir -p /etc/apt/keyrings \
    && curl -fsSL https://deb.nodesource.com/gpgkey/nodesource-repo.gpg.key | gpg --dearmor -o /etc/apt/keyrings/nodesource.gpg \
    && echo "deb [signed-by=/etc/apt/keyrings/nodesource.gpg] https://deb.nodesource.com/node_$NODE_VERSION.x nodistro main" > /etc/apt/sources.list.d/nodesource.list \
    && apt-get update \
    && apt-get install -y nodejs postgresql-client \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

RUN rustup component add clippy rustfmt

RUN npm install -g pnpm@12

# Same UID/GID as the host user, so files written to the bind mount stay yours.
RUN groupadd --force -g $WWWGROUP rust \
    && useradd -m --no-user-group -g $WWWGROUP -u $WWWUSER rust

USER rust

EXPOSE 8000 5173

CMD ["pnpm", "run", "dev"]
