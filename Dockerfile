# Stage 1: Compile Rust -> WebAssembly on Fly's Remote Builder
FROM rust:slim-bookworm AS builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    python3 \
    curl \
    binaryen \
    && rm -rf /var/lib/apt/lists/*

# Install WebAssembly target & wasm-bindgen CLI
RUN rustup target add wasm32-unknown-unknown && \
    cargo install wasm-bindgen-cli

WORKDIR /app
COPY . .

# Run the Horizon Web build script
RUN chmod +x web/build.sh && ./web/build.sh

# Stage 2: Serve static files via lightweight Caddy server
FROM caddy:2-alpine

COPY Caddyfile /etc/caddy/Caddyfile
COPY --from=builder /app/web /srv

# Remove build scripts/readmes from the public web root
RUN rm -f /srv/build.sh /srv/serve.py /srv/README.md

EXPOSE 8080
