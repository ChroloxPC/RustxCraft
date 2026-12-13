# Nix and NixOS

The repository is a flake (`flake.nix`, and the game's packages in `nix/`). It builds Kurizon from source with nixpkgs'
`rustPlatform` and holds none of Mojang's files: the game files still come from `kurizon-prepare` and your own
copy of Minecraft 26.3, as everywhere else ([hosting.md](hosting.md), step 2).

| Package | What | Systems |
|---|---|---|
| `kurizon-server` | `kurizon-server`, with `kurizon-engine` (the game without sound or controllers) beside it | Linux, macOS (Apple Silicon) |
| `kurizon-engine` | The server build of the game alone | Linux, macOS |
| `kurizon-prepare` | `kurizon-prepare`, with a JDK 25 for the exporters it compiles | Linux, macOS |
| `kurizon-client` | The game and `kurizon-ctl` | Linux, macOS |
| `kurizon-launcher` | The launcher in an FHS environment (it builds native mods with Cargo) | Linux |

```sh
nix run github:kurizon-rust/kurizon#kurizon-server -- --version
nix profile install github:kurizon-rust/kurizon#kurizon-server
```

`overlays.default` adds them to `pkgs`; on Linux, `nix develop` gives the build environment of the workspace.

## Preparing the game files

`kurizon-prepare` works in a writable folder (its pinned hashes, the exporters' sources, scratch files). The
Nix wrapper copies one to `$KURIZON_PREPARE_ROOT`, by default `~/.local/share/kurizon-nix/prepare`, unless you
pass `--root`. Write the files where you want them with `--output`:

```sh
kurizon-prepare --prepare --server-jar ~/Downloads/server.jar --output ~/kurizon/26.3
```

## A server on NixOS: `services.kurizon-server`

```nix
{
  inputs.kurizon.url = "github:kurizon-rust/kurizon";

  outputs = { nixpkgs, kurizon, ... }: {
    nixosConfigurations.box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        kurizon.nixosModules.kurizon-server
        {
          services.kurizon-server = {
            enable = true;
            eula = true;                      # you agree to https://aka.ms/MinecraftEULA
            openFirewall = true;              # port 25565 by default
            resources = "/srv/kurizon/26.3";  # the folder kurizon-prepare wrote, copied here
            init = { world = "survival"; players = [ "Alex" ]; op = "Alex"; };
            settings = { "world.difficulty" = "hard"; "server.max_players" = 10; };
          };
        }
      ];
    };
  };
}
```

- The server folder is `/var/lib/kurizon-server` (`dataDir`), owned by the `kurizon-server` user. The first
  start writes `server.toml` from `init`, as `kurizon-server init` would. Every start then sets `port`,
  `resources` and `settings` with `kurizon-server config set`, which checks them and keeps the rest of the
  file: the settings you don't name stay yours to edit.
- Give paths as strings, not Nix paths: a Nix path would copy the game files into the world-readable store.
- The service runs `kurizon-server run` and stops it with SIGTERM, which saves the world first. Manage it as
  that user: `sudo -u kurizon-server kurizon-server --dir /var/lib/kurizon-server status` (or `cmd`, `logs`,
  `backup`...).
- Nix decides the release: the update check is off (`KURIZON_NO_UPDATE_CHECK=1`) and `kurizon-server update`
  refuses, since this isn't an install.sh install.
- The unit is hardened (read-only system, no home folders, no capabilities, its own `/tmp` and devices). A
  `resources` folder under `/home` isn't visible to it: keep it elsewhere, such as `/srv`.

### Preparing on the server

Instead of `resources`, `prepare` runs `kurizon-prepare` before the server starts, from files you put on the
machine yourself: the 26.3 `server.jar` and a copy of the official launcher's game folder with 26.3 played
once (`versions/26.3`, `libraries`, `assets`), readable by the `kurizon-server` user.

```nix
services.kurizon-server.prepare = {
  enable = true;
  serverJar = "/srv/kurizon/server.jar";
  minecraftDir = "/srv/kurizon/minecraft";
};
```

It writes `/var/lib/kurizon-server/game-files`, and runs again only when the `kurizon-prepare` package or
those paths change. The `kurizon-server-prepare` unit has no network at all: nothing is ever downloaded.
