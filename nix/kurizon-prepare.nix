# kurizon-prepare: builds the game files Kurizon reads from the player's own Minecraft 26.3 and the
# server jar they downloaded themselves. Nothing of Mojang's is fetched or packaged here.
#
# It works in a "root": research-lock.json (the pinned jars' hashes), the exporters' Java sources it
# compiles against those jars, and a writable .local/ for its scratch files. The store is read-only, so
# the package keeps that root in share/kurizon/prepare and bin/kurizon-prepare (kurizon-prepare.sh)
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
  pname = "kurizon-prepare";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=kurizon-prepare"
    "--bin=kurizon-prepare"
  ];

  doCheck = false;

  postInstall = ''
    root=$out/share/kurizon/prepare
    install -Dm444 research-lock.json -t $root
    install -Dm444 crates/kurizon-prepare/src/exporters.rs -t $root/crates/kurizon-prepare/src
    mkdir -p $root/mods/kurizon/src/test
    cp -r mods/kurizon/src/test/java $root/mods/kurizon/src/test/

    mkdir -p $out/libexec
    mv $out/bin/kurizon-prepare $out/libexec/kurizon-prepare
    substitute ${./kurizon-prepare.sh} $out/bin/kurizon-prepare \
      --subst-var out \
      --subst-var-by shell ${stdenv.shell} \
      --subst-var-by coreutils ${coreutils} \
      --subst-var-by java ${jdk25_headless}
    chmod +x $out/bin/kurizon-prepare
  '';

  passthru.java = jdk25_headless;

  meta = {
    description = "Prepare Kurizon's game files from your own copy of Minecraft: Java Edition 26.3";
    homepage = "https://playkurizon.dev";
    license = lib.licenses.lgpl3Plus;
    mainProgram = "kurizon-prepare";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
