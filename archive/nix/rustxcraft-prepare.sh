#!@shell@
# rustxcraft-prepare from Nix: the program wants a writable root (research-lock.json, the exporters'
# sources, .local/ for its scratch files), which the store can't be. Unless --root is given, a copy of
# the packaged root goes to $RUSTXCRAFT_PREPARE_ROOT, by default ${XDG_DATA_HOME:-~/.local/share}/rustxcraft-nix/prepare.
set -eu
export JAVA_HOME="${JAVA_HOME:-@java@}"
for arg in "$@"; do
  case "$arg" in
    --root | --root=*) exec @out@/libexec/rustxcraft-prepare "$@" ;;
  esac
done
root="${RUSTXCRAFT_PREPARE_ROOT:-${XDG_DATA_HOME:-$HOME/.local/share}/rustxcraft-nix/prepare}"
@coreutils@/bin/mkdir -p "$root"
@coreutils@/bin/cp -R --no-preserve=mode @out@/share/rustxcraft/prepare/. "$root/"
exec @out@/libexec/rustxcraft-prepare --root "$root" "$@"
