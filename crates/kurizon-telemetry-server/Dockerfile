# Built from the repository root: docker build -f crates/kurizon-telemetry-server/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the server's Cargo.lock builds from a path (tests/test_service_images.py checks the list).
COPY crates/kurizon-addresses crates/kurizon-addresses
COPY crates/kurizon-bench crates/kurizon-bench
COPY crates/kurizon-core crates/kurizon-core
COPY crates/kurizon-guest-stack crates/kurizon-guest-stack
COPY crates/kurizon-hooks crates/kurizon-hooks
COPY crates/kurizon-perf-format crates/kurizon-perf-format
COPY crates/kurizon-platform crates/kurizon-platform
COPY crates/kurizon-system crates/kurizon-system
COPY crates/kurizon-telemetry crates/kurizon-telemetry
COPY crates/kurizon-telemetry-server crates/kurizon-telemetry-server
RUN cargo build --release --locked --manifest-path crates/kurizon-telemetry-server/Cargo.toml

FROM debian:stable-slim
COPY --from=build /src/crates/kurizon-telemetry-server/target/release/kurizon-telemetry-server /usr/local/bin/
# Behind Cloudflare (README "Hosting"): its edge sets CF-Connecting-IP to the client's address.
ENV KURIZON_TELEMETRY_DB=/data/telemetry.sqlite3 KURIZON_TELEMETRY_TRUST_PROXY=1 \
    KURIZON_TELEMETRY_CLIENT_IP_HEADER=cf-connecting-ip
CMD ["kurizon-telemetry-server"]
