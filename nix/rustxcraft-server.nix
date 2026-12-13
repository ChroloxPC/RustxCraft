# rustxcraft-server: server.toml, the CLI and the supervisor. It finds the game beside itself, so the
# engine is linked into the same bin/ (crates/rustxcraft-server/src/engine.rs `program_in`).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  rustxcraft-engine,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "rustxcraft-server";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=rustxcraft-server"
    "--bin=rustxcraft-server"
  ];

  nativeBuildInputs = [ pkg-config ];

  doCheck = false;

  postInstall = ''
    ln -s ${lib.getExe rustxcraft-engine} $out/bin/rustxcraft-engine
  '';

  passthru.engine = rustxcraft-engine;

  meta = {
    description = "Host a Minecraft: Java Edition 26.3 server with RustxCraft, the game rewritten in Rust";
    longDescription = ''
      Holds none of Mojang's files: the server reads the game files you prepare from your own copy of
      Minecraft 26.3 with rustxcraft-prepare (docs/hosting.md).
    '';
    homepage = "https://playrustxcraft.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "rustxcraft-server";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
