# The Play with friends relay, for anyone to run (docs/play-with-friends.md, "Running your own relay").
# Build context: the repository root (the workspace's manifests and lockfile):
#   docker build -f crates/rustxcraft-relay/Dockerfile -t rustxcraft-relay .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p rustxcraft-relay \
    && cp target/release/rustxcraft-relay /rustxcraft-relay

FROM debian:bookworm-slim
COPY --from=build /rustxcraft-relay /usr/local/bin/rustxcraft-relay
ENV PORT=7000
EXPOSE 7000
USER nobody
CMD ["rustxcraft-relay"]
