# RustxCraft

<p align="center">
  <img src="logo/RustxCraft-Logo.png" alt="RustxCraft" width="180">
</p>

**Created by [chrolo](https://github.com/ChroloxPC)** — Native Windows Minecraft: Java Edition 26.3 Rust Client & Launcher.

RustxCraft combines a native Rust game engine and GPUI launcher (derived from **Horizon**) with clean-room Windows implementations of official Mojang resource bootstrapping, temporary Java 25 runtime management, atomic resource activation, `.starling` / resource archive import, Microsoft device-code authentication (via Windows Credential Manager), and offline profiles for single-player, LAN, and legitimately `online-mode=false` vanilla multiplayer servers.

## Windows Quick Start

```powershell
# Build RustxCraft CLI, preparation tool, and Rust game client
cargo build --release -p rustxcraft-cli -p rustxcraft-prepare -p rustxcraft-game

# Build the native Windows GPUI launcher
cargo build --release --manifest-path launcher/Cargo.toml --bin rustxcraft-launcher

# Bootstrap official Mojang game files + prepare resources into %LOCALAPPDATA%\RustxCraft
.\target\release\rustxcraft.exe bootstrap --cleanup-java

# Create an offline profile and launch against single-player / LAN / online-mode=false servers
.\target\release\rustxcraft.exe account add-offline Player
.\target\release\rustxcraft.exe launch --server 127.0.0.1:25565
```

Or launch interactively with `.\launcher\target\release\rustxcraft-launcher.exe`.

For old or software-emulated GPUs on Windows, select DX12 (`$env:RUSTXCRAFT_GRAPHICS_API='dx12'`) or launch `--offscreen` in headless CI environments.

See:
- [RUSTXCRAFT_ARCHITECTURE.md](RUSTXCRAFT_ARCHITECTURE.md)
- [STARLING_BOOTSTRAP_RESEARCH.md](STARLING_BOOTSTRAP_RESEARCH.md)
- [GAME_RESOURCE_PIPELINE.md](GAME_RESOURCE_PIPELINE.md)
- [FEATURE_PARITY_MATRIX.md](FEATURE_PARITY_MATRIX.md)
- [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md)
- [TESTING_REPORT.md](TESTING_REPORT.md)
- [IMPLEMENTATION_ROADMAP.md](IMPLEMENTATION_ROADMAP.md)
- [LICENSE_PROVENANCE.md](LICENSE_PROVENANCE.md)

---

## Core Capabilities

- **Vanilla Minecraft 26.3 in Rust:** Survival, creative, and hardcore across Overworld, Nether, and End with native chunk generation, entities, blocks, items, redstone, shaders, and standard world save compatibility.
- **Automated Official Mojang Resource Bootstrap:** Downloads official Mojang `version_manifest_v2`, client/server JARs, libraries, Log4j config, and deduplicated assets with SHA-1 checks and atomic activation.
- **Temporary JDK 25 Preparation Pipeline:** Runs `rustxcraft-prepare` with local JDK 25 or temporarily fetched Mojang Java 25 runtime, then cleans temporary runtimes while keeping verified `rustxcraft-data.bin` resources.
- **Clean-Room Account & Profile Architecture:** Microsoft OAuth device-code auth with `entitlements/mcstore` ownership verification stored chunked in Windows Credential Manager, alongside clear offline profiles for single-player, LAN, and permitted `online-mode=false` servers.
- **GPUI Desktop Launcher & Unified CLI:** Profile switching, server management, diagnostics ZIP export (`rustxcraft diagnostics --export-zip`), content/native mods, resource packs, and shaders.

---

## Upstream Attribution & Licensing

RustxCraft builds upon the **Horizon** open-source Rust engine and launcher (founded by [Ludovic Marie](https://lu4ovic.com) and built by the Horizon contributors), licensed under the **GNU LGPL, version 3 or later** ([LICENSE](LICENSE)), with earlier merged code under the **MIT License** ([LICENSES/MIT.txt](LICENSES/MIT.txt)). Third-party crates and notices remain under their respective licenses ([THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)). Clean-room resource bootstrap and account crates authored by **chrolo** are also released under `LGPL-3.0-or-later`; no PolyForm-Shield-licensed code from Starling is included.

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
