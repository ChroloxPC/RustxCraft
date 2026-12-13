# The Play with friends relay, for anyone to run (docs/play-with-friends.md, "Running your own relay").
# Build context: the repository root (the workspace's manifests and lockfile):
#   docker build -f crates/kurizon-relay/Dockerfile -t kurizon-relay .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p kurizon-relay \
    && cp target/release/kurizon-relay /kurizon-relay

FROM debian:bookworm-slim
COPY --from=build /kurizon-relay /usr/local/bin/kurizon-relay
ENV PORT=7000
EXPOSE 7000
USER nobody
CMD ["kurizon-relay"]
