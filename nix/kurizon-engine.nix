# The server build of the game (`kurizon-client --no-default-features`): the game without sound,
# controllers or Kurizon's online extras, so it links neither ALSA nor udev. kurizon-server runs it
# headless as `kurizon-engine` (docs/hosting.md, packaging/server/Dockerfile).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "kurizon-engine";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=kurizon-client"
    "--bin=kurizon-client"
  ];
  buildNoDefaultFeatures = true;

  nativeBuildInputs = [ pkg-config ];

  # The game's tests read the prepared vanilla files in .local/, which a build never has.
  doCheck = false;

  postInstall = ''
    mv $out/bin/kurizon-client $out/bin/kurizon-engine
  '';

  meta = {
    description = "Kurizon's headless game engine, run by kurizon-server";
    homepage = "https://playkurizon.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "kurizon-engine";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
