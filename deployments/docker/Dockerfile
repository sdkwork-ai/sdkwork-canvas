FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
RUN cargo build --release -p sdkwork-api-canvas-standalone-gateway

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY database /app/database
COPY etc/oem /app/etc/oem
ENV SDKWORK_CANVAS_APP_ROOT=/app
COPY --from=builder /src/target/release/sdkwork-api-canvas-standalone-gateway /usr/local/bin/sdkwork-api-canvas-standalone-gateway
ENV SDKWORK_CANVAS_APPLICATION_PUBLIC_INGRESS_BIND=0.0.0.0:8080
EXPOSE 8080
CMD ["sdkwork-api-canvas-standalone-gateway"]
