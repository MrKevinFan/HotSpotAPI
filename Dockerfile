# ============================================================
#  Stage 1: Build
# ============================================================
FROM rust:1.85-slim-bookworm AS builder

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
      pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release 2>/dev/null || true

COPY src ./src
RUN touch src/main.rs && cargo build --release

# ============================================================
#  Stage 2: Runtime
# ============================================================
FROM debian:bookworm-slim AS runner

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
      ca-certificates && \
    rm -rf /var/lib/apt/lists/*

RUN addgroup --system --gid 1001 hotspot && \
    adduser --system --uid 1001 --ingroup hotspot hotspot

WORKDIR /app

COPY --from=builder /build/target/release/hotspot-api-rust /app/hotspot-api-rust
COPY config.toml /app/config.toml
COPY public /app/public

RUN mkdir -p /app/data /app/log && \
    chown -R hotspot:hotspot /app

USER hotspot

EXPOSE 3100

VOLUME ["/app/data", "/app/log"]

CMD ["/app/hotspot-api-rust"]
