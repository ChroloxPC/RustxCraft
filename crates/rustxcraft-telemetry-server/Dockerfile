# Built from the repository root: docker build -f crates/rustxcraft-telemetry-server/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the server's Cargo.lock builds from a path (tests/test_service_images.py checks the list).
COPY crates/rustxcraft-addresses crates/rustxcraft-addresses
COPY crates/rustxcraft-bench crates/rustxcraft-bench
COPY crates/rustxcraft-core crates/rustxcraft-core
COPY crates/rustxcraft-guest-stack crates/rustxcraft-guest-stack
COPY crates/rustxcraft-hooks crates/rustxcraft-hooks
COPY crates/rustxcraft-perf-format crates/rustxcraft-perf-format
COPY crates/rustxcraft-platform crates/rustxcraft-platform
COPY crates/rustxcraft-system crates/rustxcraft-system
COPY crates/rustxcraft-telemetry crates/rustxcraft-telemetry
COPY crates/rustxcraft-telemetry-server crates/rustxcraft-telemetry-server
RUN cargo build --release --locked --manifest-path crates/rustxcraft-telemetry-server/Cargo.toml

FROM debian:stable-slim
COPY --from=build /src/crates/rustxcraft-telemetry-server/target/release/rustxcraft-telemetry-server /usr/local/bin/
# Behind Cloudflare (README "Hosting"): its edge sets CF-Connecting-IP to the client's address.
ENV RUSTXCRAFT_TELEMETRY_DB=/data/telemetry.sqlite3 RUSTXCRAFT_TELEMETRY_TRUST_PROXY=1 \
    RUSTXCRAFT_TELEMETRY_CLIENT_IP_HEADER=cf-connecting-ip
CMD ["rustxcraft-telemetry-server"]
