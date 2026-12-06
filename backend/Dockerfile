# Multi-stage build for Agecon Rust backend (Render Free Web Service)
FROM rust:1.85-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release --bin agentlayer-backend

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/agentlayer-backend /app/agentlayer-backend
COPY --from=builder /app/migrations /app/migrations

ENV HOST=0.0.0.0
ENV PORT=8000
EXPOSE 8000

CMD ["/app/agentlayer-backend"]
