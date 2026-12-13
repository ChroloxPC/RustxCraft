# Nix and NixOS

The repository is a flake (`flake.nix`, and the game's packages in `nix/`). It builds RustxCraft from source with nixpkgs'
`rustPlatform` and holds none of Mojang's files: the game files still come from `rustxcraft-prepare` and your own
copy of Minecraft 26.3, as everywhere else ([hosting.md](hosting.md), step 2).

| Package | What | Systems |
|---|---|---|
| `rustxcraft-server` | `rustxcraft-server`, with `rustxcraft-engine` (the game without sound or controllers) beside it | Linux, macOS (Apple Silicon) |
| `rustxcraft-engine` | The server build of the game alone | Linux, macOS |
| `rustxcraft-prepare` | `rustxcraft-prepare`, with a JDK 25 for the exporters it compiles | Linux, macOS |
| `rustxcraft-client` | The game and `rustxcraft-ctl` | Linux, macOS |
| `rustxcraft-launcher` | The launcher in an FHS environment (it builds native mods with Cargo) | Linux |

```sh
nix run github:rustxcraft-rust/rustxcraft#rustxcraft-server -- --version
nix profile install github:rustxcraft-rust/rustxcraft#rustxcraft-server
```

`overlays.default` adds them to `pkgs`; on Linux, `nix develop` gives the build environment of the workspace.

## Preparing the game files

`rustxcraft-prepare` works in a writable folder (its pinned hashes, the exporters' sources, scratch files). The
Nix wrapper copies one to `$RUSTXCRAFT_PREPARE_ROOT`, by default `~/.local/share/rustxcraft-nix/prepare`, unless you
pass `--root`. Write the files where you want them with `--output`:

```sh
rustxcraft-prepare --prepare --server-jar ~/Downloads/server.jar --output ~/rustxcraft/26.3
```

## A server on NixOS: `services.rustxcraft-server`

```nix
{
  inputs.rustxcraft.url = "github:rustxcraft-rust/rustxcraft";

  outputs = { nixpkgs, rustxcraft, ... }: {
    nixosConfigurations.box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        rustxcraft.nixosModules.rustxcraft-server
        {
          services.rustxcraft-server = {
            enable = true;
            eula = true;                      # you agree to https://aka.ms/MinecraftEULA
            openFirewall = true;              # port 25565 by default
            resources = "/srv/rustxcraft/26.3";  # the folder rustxcraft-prepare wrote, copied here
            init = { world = "survival"; players = [ "Alex" ]; op = "Alex"; };
            settings = { "world.difficulty" = "hard"; "server.max_players" = 10; };
          };
        }
      ];
    };
  };
}
```

- The server folder is `/var/lib/rustxcraft-server` (`dataDir`), owned by the `rustxcraft-server` user. The first
  start writes `server.toml` from `init`, as `rustxcraft-server init` would. Every start then sets `port`,
  `resources` and `settings` with `rustxcraft-server config set`, which checks them and keeps the rest of the
  file: the settings you don't name stay yours to edit.
- Give paths as strings, not Nix paths: a Nix path would copy the game files into the world-readable store.
- The service runs `rustxcraft-server run` and stops it with SIGTERM, which saves the world first. Manage it as
  that user: `sudo -u rustxcraft-server rustxcraft-server --dir /var/lib/rustxcraft-server status` (or `cmd`, `logs`,
  `backup`...).
- Nix decides the release: the update check is off (`RUSTXCRAFT_NO_UPDATE_CHECK=1`) and `rustxcraft-server update`
  refuses, since this isn't an install.sh install.
- The unit is hardened (read-only system, no home folders, no capabilities, its own `/tmp` and devices). A
  `resources` folder under `/home` isn't visible to it: keep it elsewhere, such as `/srv`.

### Preparing on the server

Instead of `resources`, `prepare` runs `rustxcraft-prepare` before the server starts, from files you put on the
machine yourself: the 26.3 `server.jar` and a copy of the official launcher's game folder with 26.3 played
once (`versions/26.3`, `libraries`, `assets`), readable by the `rustxcraft-server` user.

```nix
services.rustxcraft-server.prepare = {
  enable = true;
  serverJar = "/srv/rustxcraft/server.jar";
  minecraftDir = "/srv/rustxcraft/minecraft";
};
```

It writes `/var/lib/rustxcraft-server/game-files`, and runs again only when the `rustxcraft-prepare` package or
those paths change. The `rustxcraft-server-prepare` unit has no network at all: nothing is ever downloaded.
