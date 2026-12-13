#!/bin/sh
# Called inside rust:alpine3.22 by game-build.yml, without release credentials.
set -eu

apk add --no-cache build-base pkgconf linux-headers alsa-lib-dev eudev-dev python3 git bash
git config --global --add safe.directory /work
# Match the shared release/SDK pin, not the image's bundled Rust or the moving stable channel.
bash tools/ci/rustup_install.sh --profile minimal --component llvm-tools
export RUSTUP_TOOLCHAIN="$(cat tools/ci/rust-version)"

# Static musl cannot dlopen the graphics/window libraries. Keep audio and controllers,
# and link against Alpine's native libraries rather than Ubuntu's glibc libraries.
export RUSTFLAGS='-C target-feature=-crt-static'
target=x86_64-unknown-linux-musl
bin="target/$target/release"
cargo build --release --locked --target "$target" \
  -p rustxcraft-official --bin rustxcraft-official -p rustxcraft-client-lib --bin rustxcraft-ctl \
  -p rustxcraft-prepare --bin rustxcraft-prepare -p rustxcraft-server --bin rustxcraft-server
# The official game (rustxcraft-client's with RustxCraft's own parts, docs/layers.md) is what players
# get, under the game's name.
cp -f "$bin/rustxcraft-official" "$bin/rustxcraft-client"
cp wasm-std/rustxcraft-wasm-std.wasm "$bin/rustxcraft-wasm-std.wasm"

set -- "$bin/rustxcraft-client" "$bin/rustxcraft-ctl" "$bin/rustxcraft-prepare" "$bin/rustxcraft-server"
python3 tools/check_imports.py --musl "$@"
python3 tools/check_cpu_baseline.py "$@"

# Even --help must never touch real player data.
export RUSTXCRAFT_HOME="$(mktemp -d)"
export RUSTXCRAFT_LAUNCHER_HOME="$(mktemp -d)"
export XDG_DATA_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$(mktemp -d)"
export RUSTXCRAFT_LAUNCHER_NO_SELF_UPDATE=1 RUSTXCRAFT_NO_AUDIO=1
"$bin/rustxcraft-client" --help > "$RUSTXCRAFT_HOME/client-help"
grep -q -- '--resources' "$RUSTXCRAFT_HOME/client-help"
"$bin/rustxcraft-ctl" --help > /dev/null
"$bin/rustxcraft-prepare" --help > "$RUSTXCRAFT_HOME/prepare-help"
grep -q -- '--minecraft-dir' "$RUSTXCRAFT_HOME/prepare-help"
for binary in rustxcraft-prepare rustxcraft-server; do
  test "$("$bin/$binary" --version)" = "$binary $RUSTXCRAFT_VERSION"
done

cargo run --locked --target "$target" -p xtask -- package \
  "$bin/rustxcraft-client" dist/rustxcraft-linux-musl-x86_64
tar -C dist -czf dist/rustxcraft-linux-musl-x86_64.tar.gz rustxcraft-linux-musl-x86_64
