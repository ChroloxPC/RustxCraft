# rustxcraft-server in a container (docs/server.md, section 3). Build context: the repository root:
#   docker build -f packaging/server/Dockerfile -t rustxcraft-server .
#
# The image holds none of Minecraft's files. Prepare them on the host from your own Minecraft 26.3
# (rustxcraft-prepare --prepare, see packaging/PLAY.txt) and mount the folder it writes, read-only:
#   docker run -d --name rustxcraft -p 25565:25565 --stop-timeout 180 \
#     -v rustxcraft-data:/data \
#     -v /path/to/.local/rustxcraft-client/26.3:/opt/rustxcraft/.local/rustxcraft-client/26.3:ro \
#     -e RUSTXCRAFT_EULA=true -e RUSTXCRAFT_WHITELIST=true -e RUSTXCRAFT_PLAYERS=Alex,Steve -e RUSTXCRAFT_OP=Alex \
#     rustxcraft-server
#
# RUSTXCRAFT_EULA=true accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for this server. The first
# start writes /data/server.toml from RUSTXCRAFT_* (EULA, WORLD, SEED, PORT, WHITELIST, PLAYERS, OP); later
# starts use the file. Manage it with `docker exec rustxcraft rustxcraft-server status|cmd|backup|logs ...`.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# Optional override for builds from a gitless source archive; git clones resolve HEAD from .git.
ARG RUSTXCRAFT_GAME_BUILD_ID
# The server build of the game (no sound, no controllers: it needs neither ALSA nor udev) as rustxcraft-engine.
RUN cargo build --release --locked -p rustxcraft-game --no-default-features --bin rustxcraft-client \
    && cargo build --release --locked -p rustxcraft-server --bin rustxcraft-server \
    && mkdir /out && cp target/release/rustxcraft-client /out/rustxcraft-engine && cp target/release/rustxcraft-server /out/

FROM debian:bookworm-slim
RUN useradd --system --home-dir /data --shell /usr/sbin/nologin rustxcraft \
    && mkdir -p /data /opt/rustxcraft/.local/rustxcraft-client \
    && chown rustxcraft:rustxcraft /data
COPY --from=build /out/ /opt/rustxcraft/
ENV PATH=/opt/rustxcraft:$PATH \
    RUSTXCRAFT_NO_AUDIO=1
WORKDIR /data
VOLUME /data
EXPOSE 25565
USER rustxcraft
# SIGTERM makes rustxcraft-server stop the game cleanly (it saves first): give it --stop-timeout 180.
CMD ["sh", "-c", "test -f server.toml || rustxcraft-server init --yes || exit 1; exec rustxcraft-server run"]
