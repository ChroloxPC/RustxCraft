# rustxcraft-prepare: builds the game files RustxCraft reads from the player's own Minecraft 26.3 and the
# server jar they downloaded themselves. Nothing of Mojang's is fetched or packaged here.
#
# It works in a "root": research-lock.json (the pinned jars' hashes), the exporters' Java sources it
# compiles against those jars, and a writable .local/ for its scratch files. The store is read-only, so
# the package keeps that root in share/rustxcraft/prepare and bin/rustxcraft-prepare (rustxcraft-prepare.sh)
# copies it somewhere writable unless --root is given. The exporters need a JDK of the pinned Java
# version (25): the default JAVA_HOME.
{
  lib,
  stdenv,
  rustPlatform,
  callPackage,
  coreutils,
  jdk25_headless,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "rustxcraft-prepare";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=rustxcraft-prepare"
    "--bin=rustxcraft-prepare"
  ];

  doCheck = false;

  postInstall = ''
    root=$out/share/rustxcraft/prepare
    install -Dm444 research-lock.json -t $root
    install -Dm444 crates/rustxcraft-prepare/src/exporters.rs -t $root/crates/rustxcraft-prepare/src
    mkdir -p $root/mods/rustxcraft/src/test
    cp -r mods/rustxcraft/src/test/java $root/mods/rustxcraft/src/test/

    mkdir -p $out/libexec
    mv $out/bin/rustxcraft-prepare $out/libexec/rustxcraft-prepare
    substitute ${./rustxcraft-prepare.sh} $out/bin/rustxcraft-prepare \
      --subst-var out \
      --subst-var-by shell ${stdenv.shell} \
      --subst-var-by coreutils ${coreutils} \
      --subst-var-by java ${jdk25_headless}
    chmod +x $out/bin/rustxcraft-prepare
  '';

  passthru.java = jdk25_headless;

  meta = {
    description = "Prepare RustxCraft's game files from your own copy of Minecraft: Java Edition 26.3";
    homepage = "https://playrustxcraft.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "rustxcraft-prepare";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
