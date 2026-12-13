# The game (rustxcraft-client, with sound, controllers and RustxCraft's extras) and rustxcraft-ctl, the tool
# that drives it (docs/agent-control.md). Start it with `rustxcraft-client --resources DIR`, DIR being
# what rustxcraft-prepare wrote.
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
  pname = "rustxcraft-client";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=rustxcraft-client"
    "--bin=rustxcraft-client"
    "--package=rustxcraft-client-lib"
    "--bin=rustxcraft-ctl"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    alsa-lib
    udev
  ];

  doCheck = false;

  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopened} $out/bin/rustxcraft-client
  '';

  meta = {
    description = "RustxCraft, Minecraft: Java Edition 26.3 rewritten in Rust, and rustxcraft-ctl";
    homepage = "https://playrustxcraft.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "rustxcraft-client";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
