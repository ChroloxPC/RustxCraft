# Developer acceptance workflow

Use a disposable server folder and fresh homes when developing:

```sh
SCRATCH=$(mktemp -d)
export RUSTXCRAFT_HOME="$SCRATCH/game" RUSTXCRAFT_LAUNCHER_HOME="$SCRATCH/launcher"
export XDG_DATA_HOME="$SCRATCH/data" XDG_CONFIG_HOME="$SCRATCH/config"
export RUSTXCRAFT_NO_AUDIO=1 RUSTXCRAFT_LAUNCHER_NO_SELF_UPDATE=1
export RUSTXCRAFT_LAUNCHER_TRASH="$SCRATCH/trash"
export RUSTXCRAFT_LAUNCHER_CLIPBOARD="$SCRATCH/clipboard"
export RUSTXCRAFT_LAUNCHER_DESKTOP="$SCRATCH/desktop"
```

Install and prepare the base release in that scratch launcher home first, then test your own licensed bundle:

1. `rustxcraft-launcher native-build bundle/ --server-output $ENGINE --version TAG --trust-native-code` (scratch homes,
   `RUSTXCRAFT_NO_AUDIO=1`, `RUSTXCRAFT_LAUNCHER_NO_SELF_UPDATE=1`).
2. `rustxcraft-server --dir SERVER config set engine.path=$ENGINE/rustxcraft-engine`; `rustxcraft-server --dir SERVER run`.
3. Join with the same mod's client half where the hook needs one; test lifecycle, tick, command and net hooks.
4. Headless compatibility: the mod's server code must not require an audio device; run the server audio-free (`RUSTXCRAFT_NO_AUDIO=1`).
