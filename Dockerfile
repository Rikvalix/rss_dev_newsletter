# syntax=docker/dockerfile:1

FROM lukemathwalker/cargo-chef:0.1.78-rust-alpine3.24 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin rss_dev_newsletter

FROM debian:trixie-slim AS runner

RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt,sharing=locked \
    apt-get update \
    && apt-get install -y ca-certificates \
    && apt-get install -y --no-install-recommends curl \
    && groupadd --gid 1001 appuser \
    && useradd --uid 1001 --gid 1001 --home-dir /app --shell /usr/sbin/nologin appuser

WORKDIR /app

COPY --chown=1001:1001 --from=builder /app/target/release/rss_dev_newsletter /app/server
COPY --chown=1001:1001 ./config/default.toml config/
COPY --chown=1001:1001 ./config/ai/ config/ai/

EXPOSE 8080
USER appuser

ENTRYPOINT ["/app/server"]
