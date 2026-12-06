# syntax=docker/dockerfile:1
# taiga-front-rust: a from-scratch Dioxus/WASM replacement for taiga-front's
# AngularJS UI. See PLAN.md for scope and rollout.

FROM rust:1-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
# Cache mounts keep the downloaded crates and dioxus-cli's own build across
# CI runs (exported/restored via the workflow's cache-to/cache-from), so an
# unrelated source change doesn't force recompiling dioxus-cli or every
# dependency from zero - only what actually changed. The registry/git mounts
# are reused below for the app build for the same reason.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    rustup target add wasm32-unknown-unknown && cargo install --locked dioxus-cli
COPY Cargo.toml Cargo.lock* Dioxus.toml ./
COPY src ./src
COPY assets ./assets
COPY index.html ./
# /app/target is also a cache mount, so its contents don't persist into the
# image layer on their own - copy the built output out to a plain directory
# before the mount is torn down.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    dx build --platform web --release && \
    cp -r /app/target/dx/taiga-front-rust/release/web/public /app/dist

FROM nginx:stable-alpine
LABEL maintainer="marshalleq"

RUN apk update && apk upgrade --no-cache

COPY docker/default.conf /etc/nginx/conf.d/default.conf
COPY docker/config_env_subst.sh /docker-entrypoint.d/30_config_env_subst.sh
RUN chmod +x /docker-entrypoint.d/30_config_env_subst.sh

COPY --from=builder /app/dist /usr/share/nginx/html
COPY docker/conf.json.template /usr/share/nginx/html/
