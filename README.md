<div align="center">

<img src="logo/RustxCraft-Logo.png" alt="RustxCraft Logo" width="188" />

# RustxCraft

**Native Windows 11 x64 Minecraft: Java Edition 26.3 Client, GPUI Launcher & Mojang Bootstrapper in Rust**

Created by **[chrolo](https://github.com/ChroloxPC)**

[![GitHub Page](https://img.shields.io/badge/GitHub%20Page-chroloxpc.github.io%2FRustxCraft-ea6324?style=for-the-badge&logo=githubpages&logoColor=white)](https://chroloxpc.github.io/RustxCraft/)
[![Minecraft 26.3](https://img.shields.io/badge/Minecraft-Java%20Edition%2026.3-2ea043?style=for-the-badge)](docs/native-client.md)
[![Windows x64](https://img.shields.io/badge/Platform-Windows%2011%20x64-0078d4?style=for-the-badge&logo=windows&logoColor=white)](.github/workflows/rustxcraft-windows.yml)
[![MIT / LGPL-3.0](https://img.shields.io/badge/License-MIT%20%2B%20LGPL--3.0--or--later-orange?style=for-the-badge)](LICENSE)

[Showcase Site](https://chroloxpc.github.io/RustxCraft/) • [Engine & GPU Tweaks](#engine--renderer-tweaks) • [Bootstrap Pipeline](#mojang-bootstrap--archive-pipeline) • [Windows Quick Start](#windows-quick-start) • [Credits & Licensing](#contributors--licensing)

</div>

---

**RustxCraft** unifies a high-performance native Rust Minecraft engine and GPUI desktop launcher (derived from **Horizon**) with clean-room Windows-first capabilities inspired by **Starling**: automated official Mojang resource bootstrapping, temporary Java 25 management with automatic cleanup, `.starling` / `.zip` / `.hmod` archive importing, Microsoft device-code authentication in Windows Credential Manager, and explicit offline profiles for single-player, LAN, and legitimately `online-mode=false` vanilla multiplayer servers.

---

## Visual Showcase & Core Tweaks

### 1. Native Windows 11 GPUI Launcher

<p align="center">
  <img src="site/assets/images/launcher-showcase.jpg" alt="RustxCraft Native GPUI Windows Launcher" width="880" />
</p>

Built with **gpui-fast** for crisp native Windows responsiveness (`rustxcraft-launcher.exe` & self-installing `rustxcraft-launcher-setup.exe`):

- **Unified Navigation:** Home/Play, Worlds, Multiplayer Servers, Mods, Resource Packs, Shaders, Diagnostics ZIP export, and Video/System Settings.
- **Standalone Windows Installer:** Quiet user-space setup (`%LOCALAPPDATA%\Programs\RustxCraft Launcher`), Windows Uninstall registry integration, and clean removal (`uninstall --quiet --remove-data`).
- **One-Click Resource & Account Flows:** Mojang download telemetry with pause/cancel/retry, existing launcher discovery (Official, Prism, MultiMC, Modrinth, ATLauncher), and instant profile switching.

---

### 2. Native Rust `wgpu` Renderer & GPU / Memory Tweaks

<p align="center">
  <img src="site/assets/images/gpu-tweaks-showcase.jpg" alt="RustxCraft GPU Culling, DX12/Vulkan Shaders, and Performance Tweaks" width="880" />
</p>

Zero-JVM rendering and simulation engine (`rustxcraft-client.exe`) tuned for predictable frame pacing on Intel, AMD, and NVIDIA Windows GPUs:

- **Graphics Backends & Present Modes:** Select **DirectX 12**, **Vulkan**, or **OpenGL** (`Options → Video Settings → Advanced`), tear-free **Mailbox** swapchain (7-image ring when supported), FIFO, or Immediate pacing, plus HDR calibration.
- **GPU & World Culling Tweaks:** Hardware **GPU Culling**, async entity & particle culling, cave culling, leaf culling, opaque ice toggle, **Block-Entity Caches** (chests, signs, shulker boxes, banners, bells, decorated pots), and **LOD Distance / Far Detail**.
- **Upscaling, AA & Extras:** Dynamic Resolution targeting FPS, Resolution Scale, **FXAA / TAA / TAA Upscaling**, **Better Grass** (`Off`, `Fast`, `Fancy`, `Pack default`), **Fullbright**, **Dynamic Lights**, **Distant Plant Dither**, and `.hshader` / classic `shaders/` packs with shadow cache and ray-query support.
- **Allocator & Windows Binary Tweaks:** Custom **`mimalloc`** allocator with zero-GC pauses and built-in `rustxcraft-ctl memory` / `alloc-count` telemetry, optional **`windows-segment-heap`** manifest tuning, and static CRT builds (`-C target-feature=+crt-static`) with zero external `VCRUNTIME140.dll` dependency.

#### Built-in Graphics Presets (`docs/graphics.md`)

| Tweak / Setting | Full Performance | Performance | Balanced | Quality | Ultra |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Render Distance** | `6` | `8` | `12` | `16` | `24` |
| **Simulation Distance** | `5` | `6` | `8` | `12` | `12` |
| **Clouds** | Off | Off | Fast | Fancy | Fancy |
| **Particles** | Minimal | Minimal | Decreased | All | All |
| **Biome Blend** | Off | Off | `3×3` | `5×5` | `7×7` |
| **Mipmap Levels** | `0` | `0` | `2` | `4` | `4` |
| **Entity Distance** | `50%` | `50%` | `75%` | `100%` | `150%` |
| **Cutout Leaves** | Off | Off | On | On | On |
| **LOD Distance** | Off | Off | Off | `64` | `128` |
| **Opaque Ice** | On | Off | Off | Off | Off |
| **Resolution Scale** | `75%` | `100%` | `100%` | `100%` | `100%` |
| **Anti-Aliasing** | Off | Off | Off | FXAA | FXAA |
| **Distant Plant Dither** | Off | Off | Off | Off | On |

---

### 3. Mojang Bootstrap & Java 25 Auto-Cleanup

<p align="center">
  <img src="site/assets/images/bootstrap-pipeline.jpg" alt="Mojang Bootstrap, SHA-1 Verification, Temporary JDK 25, and Atomic Resource Activation" width="880" />
</p>

- **Official Mojang Acquisition (`crates/rustxcraft-resources`):** Fetches official `version_manifest_v2.json`, client/server JARs, libraries, Log4j configs, and deduplicated assets via **16-way parallel `.part` downloads** with **SHA-1 verification**.
- **Temporary Java 25 Cleanup:** Uses local JDK 25 (`javac` + `java`) or fetches Mojang's runtime during `rustxcraft bootstrap --cleanup-java`, runs `rustxcraft-prepare` to export schema-v7 `rustxcraft-data.bin` resources, and deletes temporary Java runtimes automatically afterward.
- **Atomic Activation & Rollback:** Stages assets before atomic activation, keeping existing prepared versions valid on interrupted upgrades.
- **Universal Importer (`rustxcraft import`):** Auto-classifies `.starling`, `.zip`, and `.hmod` packages into resource packs, shader packs, datapacks, or mods without leaving broken leftovers.

---

### 4. Microsoft Account & Offline / LAN Multiplayer

<p align="center">
  <img src="site/assets/images/multiplayer-accounts.jpg" alt="Strict Separation of Microsoft Online-Mode Auth and Offline/LAN Profiles" width="880" />
</p>

- **Microsoft Device-Code Auth (`crates/rustxcraft-accounts`):** Full OAuth 2.0 device flow (`XboxLive` → `XSTS` → `Minecraft` + `entitlements/mcstore` ownership verification), storing secrets chunked inside **Windows Credential Manager** (or `ChaCha20-Poly1305` fallback) and handing sessions off via single-use `--session-file` read-and-delete.
- **Explicit Offline / LAN Profiles:** Separate offline identity (`--name <Player>`) compatible with single-player, LAN worlds, and vanilla servers configured with `online-mode=false`, without spoofing or bypassing Mojang online-mode authentication.

---

## Windows Quick Start

Requires Rust `1.95+` (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools + Windows SDK, and JDK 25 (`javac` + `java`).

```powershell
$env:RUSTFLAGS = "-Zthreads=8 -C target-feature=+crt-static"

# Build CLI, resource preparer, and native Rust engine
cargo build --release -p rustxcraft-cli -p rustxcraft-prepare
cargo build --release -p rustxcraft-game

# Build the native GPUI Windows desktop launcher
cargo build --release --manifest-path launcher/Cargo.toml --bin rustxcraft-launcher

# Bootstrap official Mojang 26.3 files + prepare engine resources + clean temp Java
.\target\release\rustxcraft.exe bootstrap --repo-root . --cleanup-java

# Play single-player or LAN / online-mode=false server with an offline profile
.\target\release\rustxcraft.exe account add-offline DevTester
.\target\release\rustxcraft.exe launch --repo-root . --offline-name DevTester

# Or launch the interactive Windows GPUI launcher
.\launcher\target\release\rustxcraft-launcher.exe
```

Microsoft sign-in (`RUSTXCRAFT_MSA_CLIENT_ID` set to your Azure app client ID):

```powershell
.\target\release\rustxcraft.exe account sign-in
.\target\release\rustxcraft.exe launch --repo-root . --server play.example.net:25565
```

---

## Documentation Index

- [Architecture Overview](RUSTXCRAFT_ARCHITECTURE.md)
- [Graphics & Video Tweaks Reference](docs/graphics.md)
- [Memory & Allocator Telemetry](docs/memory.md)
- [Game Resource & Bootstrap Pipeline](GAME_RESOURCE_PIPELINE.md)
- [Starling Bootstrap Clean-Room Research](STARLING_BOOTSTRAP_RESEARCH.md)
- [Implementation Status & Testing Report](IMPLEMENTATION_STATUS.md) • [TESTING_REPORT.md](TESTING_REPORT.md)
- [Credits & Upstream Notices](CREDITS.md) • [Third-Party Notices](THIRD_PARTY_NOTICES.md) • [License Provenance](LICENSE_PROVENANCE.md)

---

## Contributors & Licensing

**Created by:** **chrolo** (`ChroloxPC`)

**Key Contributors & Inspirations:**
- **Horizon** ([Ludovic Marie](https://lu4ovic.com) & the Horizon contributors) — Foundational Rust Minecraft: Java Edition engine, `wgpu` rendering pipeline, multiplayer networking, and GPUI desktop launcher base ([LICENSES/LGPL-3.0.txt](LICENSES/LGPL-3.0.txt)).
- **Starling** ([starling-client/starling](https://github.com/starling-client/starling)) — Architectural research & clean-room inspiration for Mojang bootstrap orchestration, temporary JDK cleanup, `.starling` archive classification, and offline-mode profile separation (implemented clean-room by **chrolo**; zero PolyForm-Shield source files are included).

**License Model:**
- **Original RustxCraft crates (`crates/rustxcraft-resources`, `crates/rustxcraft-accounts`, `crates/rustxcraft-cli`), documentation, and `site/` showcase:** Licensed under the **[MIT License](LICENSE)**.
- **Horizon-derived engine & launcher base:** Remains under **GNU LGPL-3.0-or-later** ([LICENSES/LGPL-3.0.txt](LICENSES/LGPL-3.0.txt) / [LICENSES/GPL-3.0.txt](LICENSES/GPL-3.0.txt)), with pre-transition MIT files ([LICENSES/MIT.txt](LICENSES/MIT.txt)) and third-party notices preserved in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

---

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; official game code and assets remain subject to the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
