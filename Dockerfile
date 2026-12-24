# syntax=docker/dockerfile:1

# Frontend assets.
FROM node:24-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY . .
RUN npm run build

# The server binary, with the migrations compiled in.
FROM rust:1-slim-trixie AS server
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/build,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    cargo build --release --locked \
    && cp target/release/riki /usr/local/bin/riki

FROM debian:trixie-slim
LABEL org.opencontainers.image.title="Riki" \
      org.opencontainers.image.description="A self-hosted wiki for your team's secrets" \
      org.opencontainers.image.source="https://github.com/invocation97/riki" \
      org.opencontainers.image.licenses="MIT"

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --home-dir /app riki

WORKDIR /app
COPY --from=server /usr/local/bin/riki /usr/local/bin/riki
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY --chown=riki:riki storage ./storage

USER riki
ENV APP_ENV=production \
    APP_DEBUG=false \
    APP_BASE_PATH=/app \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr

EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=20s CMD curl -fsS http://127.0.0.1:8000/up || exit 1

# Serves the app. Run `riki queue:work` and `riki schedule:work` from the same image alongside it.
CMD ["riki"]
