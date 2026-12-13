# The server build of the game (`rustxcraft-client --no-default-features`): the game without sound,
# controllers or RustxCraft's online extras, so it links neither ALSA nor udev. rustxcraft-server runs it
# headless as `rustxcraft-engine` (docs/hosting.md, packaging/server/Dockerfile).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "rustxcraft-engine";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=rustxcraft-client"
    "--bin=rustxcraft-client"
  ];
  buildNoDefaultFeatures = true;

  nativeBuildInputs = [ pkg-config ];

  # The game's tests read the prepared vanilla files in .local/, which a build never has.
  doCheck = false;

  postInstall = ''
    mv $out/bin/rustxcraft-client $out/bin/rustxcraft-engine
  '';

  meta = {
    description = "RustxCraft's headless game engine, run by rustxcraft-server";
    homepage = "https://playrustxcraft.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "rustxcraft-engine";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
