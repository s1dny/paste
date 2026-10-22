FROM rust:1.99.1-slim-trixie AS builder

WORKDIR /app

COPY . .
RUN cargo build --release --locked

FROM debian:trixie-slim

WORKDIR /app

LABEL org.opencontainers.image.source="https://git.aza.network/aza/paste"

COPY --from=builder /app/target/release/paste /app/paste
COPY --from=builder /app/static /app/static

EXPOSE 3000

ENTRYPOINT ["/app/paste"]
