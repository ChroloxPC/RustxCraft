#!/bin/sh
# Starts rustxcraft-server in the server folder of a hosting panel (the Pterodactyl egg; docs/hosting.md).
# The program sits in ./rustxcraft/, the prepared game files in ./resources/. The first start writes server.toml
# from the panel's RUSTXCRAFT_* variables (rustxcraft-server init: RUSTXCRAFT_EULA, WORLD, SEED, WHITELIST, PLAYERS, OP,
# ONLINE); the port always follows the panel's allocation (SERVER_PORT).
cd "$(dirname "$0")" || exit 1
if [ ! -f server.toml ]; then
  ./rustxcraft/rustxcraft-server init --yes --port "${SERVER_PORT:-25565}" || exit 1
fi
sed -i "s/^port = .*/port = ${SERVER_PORT:-25565}/" server.toml
exec ./rustxcraft/rustxcraft-server run
