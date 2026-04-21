FROM rust:1.75-slim as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source
COPY src ./src

# Build release
RUN cargo build --release --bin privacy-router

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/privacy-router /usr/local/bin/

ENV SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
ENV ROUTING_FEE_BPS=10
ENV MAX_HOPS=3
ENV TIMEOUT_SECONDS=30

EXPOSE 8080

CMD ["privacy-router"]
