# kurizon-server in a container (docs/server.md, section 3). Build context: the repository root:
#   docker build -f packaging/server/Dockerfile -t kurizon-server .
#
# The image holds none of Minecraft's files. Prepare them on the host from your own Minecraft 26.3
# (kurizon-prepare --prepare, see packaging/PLAY.txt) and mount the folder it writes, read-only:
#   docker run -d --name kurizon -p 25565:25565 --stop-timeout 180 \
#     -v kurizon-data:/data \
#     -v /path/to/.local/kurizon-client/26.3:/opt/kurizon/.local/kurizon-client/26.3:ro \
#     -e KURIZON_EULA=true -e KURIZON_WHITELIST=true -e KURIZON_PLAYERS=Alex,Steve -e KURIZON_OP=Alex \
#     kurizon-server
#
# KURIZON_EULA=true accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for this server. The first
# start writes /data/server.toml from KURIZON_* (EULA, WORLD, SEED, PORT, WHITELIST, PLAYERS, OP); later
# starts use the file. Manage it with `docker exec kurizon kurizon-server status|cmd|backup|logs ...`.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# Optional override for builds from a gitless source archive; git clones resolve HEAD from .git.
ARG KURIZON_GAME_BUILD_ID
# The server build of the game (no sound, no controllers: it needs neither ALSA nor udev) as kurizon-engine.
RUN cargo build --release --locked -p kurizon-game --no-default-features --bin kurizon-client \
    && cargo build --release --locked -p kurizon-server --bin kurizon-server \
    && mkdir /out && cp target/release/kurizon-client /out/kurizon-engine && cp target/release/kurizon-server /out/

FROM debian:bookworm-slim
RUN useradd --system --home-dir /data --shell /usr/sbin/nologin kurizon \
    && mkdir -p /data /opt/kurizon/.local/kurizon-client \
    && chown kurizon:kurizon /data
COPY --from=build /out/ /opt/kurizon/
ENV PATH=/opt/kurizon:$PATH \
    KURIZON_NO_AUDIO=1
WORKDIR /data
VOLUME /data
EXPOSE 25565
USER kurizon
# SIGTERM makes kurizon-server stop the game cleanly (it saves first): give it --stop-timeout 180.
CMD ["sh", "-c", "test -f server.toml || kurizon-server init --yes || exit 1; exec kurizon-server run"]
