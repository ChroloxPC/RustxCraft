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
  -p kurizon-official --bin kurizon-official -p kurizon-client-lib --bin kurizon-ctl \
  -p kurizon-prepare --bin kurizon-prepare -p kurizon-server --bin kurizon-server
# The official game (kurizon-client's with Kurizon's own parts, docs/layers.md) is what players
# get, under the game's name.
cp -f "$bin/kurizon-official" "$bin/kurizon-client"
cp wasm-std/kurizon-wasm-std.wasm "$bin/kurizon-wasm-std.wasm"

set -- "$bin/kurizon-client" "$bin/kurizon-ctl" "$bin/kurizon-prepare" "$bin/kurizon-server"
python3 tools/check_imports.py --musl "$@"
python3 tools/check_cpu_baseline.py "$@"

# Even --help must never touch real player data.
export KURIZON_HOME="$(mktemp -d)"
export KURIZON_LAUNCHER_HOME="$(mktemp -d)"
export XDG_DATA_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$(mktemp -d)"
export KURIZON_LAUNCHER_NO_SELF_UPDATE=1 KURIZON_NO_AUDIO=1
"$bin/kurizon-client" --help > "$KURIZON_HOME/client-help"
grep -q -- '--resources' "$KURIZON_HOME/client-help"
"$bin/kurizon-ctl" --help > /dev/null
"$bin/kurizon-prepare" --help > "$KURIZON_HOME/prepare-help"
grep -q -- '--minecraft-dir' "$KURIZON_HOME/prepare-help"
for binary in kurizon-prepare kurizon-server; do
  test "$("$bin/$binary" --version)" = "$binary $KURIZON_VERSION"
done

cargo run --locked --target "$target" -p xtask -- package \
  "$bin/kurizon-client" dist/kurizon-linux-musl-x86_64
tar -C dist -czf dist/kurizon-linux-musl-x86_64.tar.gz kurizon-linux-musl-x86_64
