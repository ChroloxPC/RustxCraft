# The game (kurizon-client, with sound, controllers and Kurizon's extras) and kurizon-ctl, the tool
# that drives it (docs/agent-control.md). Start it with `kurizon-client --resources DIR`, DIR being
# what kurizon-prepare wrote.
{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  callPackage,
  alsa-lib,
  udev,
  vulkan-loader,
  wayland,
  libxkbcommon,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  version,
}:
let
  # wgpu and winit open these with dlopen, so the linker never records them.
  dlopened = [
    vulkan-loader
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];
in
rustPlatform.buildRustPackage {
  pname = "kurizon-client";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=kurizon-client"
    "--bin=kurizon-client"
    "--package=kurizon-client-lib"
    "--bin=kurizon-ctl"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    alsa-lib
    udev
  ];

  doCheck = false;

  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopened} $out/bin/kurizon-client
  '';

  meta = {
    description = "Kurizon, Minecraft: Java Edition 26.3 rewritten in Rust, and kurizon-ctl";
    homepage = "https://playkurizon.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "kurizon-client";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
