# taiga-front-rust: a from-scratch Dioxus/WASM replacement for taiga-front's
# AngularJS UI. See PLAN.md for scope and rollout.

FROM rust:1-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
RUN rustup target add wasm32-unknown-unknown && cargo install --locked dioxus-cli
COPY Cargo.toml Cargo.lock* Dioxus.toml ./
COPY src ./src
COPY assets ./assets
COPY index.html ./
RUN dx build --platform web --release

FROM nginx:stable-alpine
LABEL maintainer="marshalleq"

RUN apk update && apk upgrade --no-cache

COPY docker/default.conf /etc/nginx/conf.d/default.conf
COPY docker/config_env_subst.sh /docker-entrypoint.d/30_config_env_subst.sh
RUN chmod +x /docker-entrypoint.d/30_config_env_subst.sh

COPY --from=builder /app/target/dx/taiga-front-rust/release/web/public /usr/share/nginx/html
COPY docker/conf.json.template /usr/share/nginx/html/
