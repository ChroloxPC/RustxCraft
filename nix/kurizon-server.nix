# kurizon-server: server.toml, the CLI and the supervisor. It finds the game beside itself, so the
# engine is linked into the same bin/ (crates/kurizon-server/src/engine.rs `program_in`).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  kurizon-engine,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "kurizon-server";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=kurizon-server"
    "--bin=kurizon-server"
  ];

  nativeBuildInputs = [ pkg-config ];

  doCheck = false;

  postInstall = ''
    ln -s ${lib.getExe kurizon-engine} $out/bin/kurizon-engine
  '';

  passthru.engine = kurizon-engine;

  meta = {
    description = "Host a Minecraft: Java Edition 26.3 server with Kurizon, the game rewritten in Rust";
    longDescription = ''
      Holds none of Mojang's files: the server reads the game files you prepare from your own copy of
      Minecraft 26.3 with kurizon-prepare (docs/hosting.md).
    '';
    homepage = "https://playkurizon.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "kurizon-server";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
