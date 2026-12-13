<div align="center">

<img src="logo/RustxCraft-Logo.png" alt="RustxCraft Logo" width="188" />

# RustxCraft

**Native Windows 11 x64 Minecraft: Java Edition 26.3 Client, GPUI Launcher & Mojang Bootstrapper in Rust**

Created by **[chrolo](https://github.com/ChroloxPC)**

[![GitHub Page](https://img.shields.io/badge/GitHub%20Page-chroloxpc.github.io%2FRustxCraft-ea6324?style=for-the-badge&logo=githubpages&logoColor=white)](https://chroloxpc.github.io/RustxCraft/)
[![Beta Release v1.0.0-beta.1](https://img.shields.io/badge/Release-v1.0.0--beta.1%20(Test)-f59e0b?style=for-the-badge&logo=github&logoColor=white)](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)
[![Minecraft 26.3](https://img.shields.io/badge/Minecraft-Java%20Edition%2026.3-2ea043?style=for-the-badge)](docs/native-client.md)
[![Windows x64](https://img.shields.io/badge/Platform-Windows%2011%20x64-0078d4?style=for-the-badge&logo=windows&logoColor=white)](.github/workflows/rustxcraft-windows.yml)
[![MIT / LGPL-3.0](https://img.shields.io/badge/License-MIT%20%2B%20LGPL--3.0--or--later-orange?style=for-the-badge)](LICENSE)

[Showcase Site](https://chroloxpc.github.io/RustxCraft/) • [v1.0.0-beta.1 Release](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1) • [Prerequisites & Installation](#prerequisites--system-requirements) • [Engine & GPU Tweaks](#visual-showcase--core-tweaks) • [Credits & Licensing](#contributors--licensing)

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

---

## Prerequisites & System Requirements

### Runtime Requirements (End Users & Beta Testers)

| Requirement | Minimum / Notes |
| :--- | :--- |
| **Operating System** | **Windows 10 / Windows 11 (64-bit x86_64)** |
| **GPU & Drivers** | **DirectX 12**, **Vulkan 1.2+**, or **OpenGL** capable GPU (Intel, AMD, or NVIDIA with current drivers). For integrated/DX12 GPUs, run `python tools/ci/fetch_dxc.py <output-dir>` to include `dxcompiler.dll`. |
| **RAM & Disk Space** | **4 GB+ RAM** (8 GB recommended) and **2 GB+ free space** under `%APPDATA%\RustxCraft` & `%LOCALAPPDATA%\RustxCraft` for Mojang 26.3 downloads, prepared resources, and saves. |
| **Java 25 (First-Run Prep)** | **JDK 25** (`javac` + `java`) or temporary Mojang runtime fetch during `rustxcraft bootstrap`; use `--cleanup-java` to remove temporary Java after `rustxcraft-data.bin` preparation completes. |
| **Accounts** | Microsoft Account (with Minecraft: Java Edition entitlement) for **online-mode** servers; **Offline Profile** works standalone for single-player, LAN, and `online-mode=false` servers. |

### Release Downloads (`v1.0.0-beta.1` Windows 11 x64)

Download prebuilt static-CRT Windows x64 binaries from the **[v1.0.0-beta.1 Release](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)**:

- **`RustxCraft-v1.0.0-beta.1-Windows-x64.zip`** — Complete portable Windows x64 bundle (`rustxcraft-client.exe`, `rustxcraft-launcher.exe`, `rustxcraft.exe`, `rustxcraft-prepare.exe`, `rustxcraft-launcher-setup.exe`, `dxcompiler.dll`, notices & `SHA256SUMS.txt`).
- **`rustxcraft-launcher-setup.exe`** — Standalone user-space installer for `rustxcraft-launcher.exe` (`%LOCALAPPDATA%\Programs\RustxCraft Launcher`).

### Build-from-Source Prerequisites (Windows 11 x64 MSVC)

1. **Git (with LF preservation):** Install Git for Windows and run `git config --global core.autocrlf false` **before cloning** so fixture tests pass.
2. **Visual Studio 2022 / 2026 Build Tools:** Install the **Desktop development with C++** workload (MSVC v143+ x64 compiler/linker + Windows 10/11 SDK for `rc.exe` and Win32 `.lib` dependencies). Run Cargo from the **x64 Native Tools Command Prompt for VS** (or PowerShell with MSVC in `PATH`).
3. **Rust Toolchain `1.95+`:** Install via [rustup](https://rustup.rs/) with target `x86_64-pc-windows-msvc` (stable works automatically via [.cargo/config.toml](.cargo/config.toml)'s `RUSTC_BOOTSTRAP = "1"`).
4. **JDK 25 (`javac` + `java`):** Install Eclipse Temurin / OpenJDK **25** and ensure `JAVA_HOME` and `PATH` expose both `javac.exe` and `java.exe`.
5. **Python 3.10+:** Used for PE architecture & DLL import verification scripts (`tools/check_pe_arch.py`, `tools/check_imports.py`) and optional DXC download (`tools/ci/fetch_dxc.py`).

---

## Step-by-Step Windows Installation (`v1.0.0-beta.1`)

### Step 1 — Clone & Verify Environment

```powershell
git config --global core.autocrlf false
git clone https://github.com/ChroloxPC/RustxCraft.git
cd RustxCraft
git checkout v1.0.0-beta.1

rustc --version
rustup target list --installed   # confirm x86_64-pc-windows-msvc
where.exe cl.exe                 # confirm MSVC x64 tools
where.exe rc.exe                 # confirm Windows SDK resource compiler
javac -version                   # expect 25.x
python --version                 # expect 3.10+
```

### Step 2 — Build All 4 Windows Executables (Static CRT)

```powershell
$env:RUSTFLAGS = "-Zthreads=8 -C target-feature=+crt-static"

# Build CLI, Resource Preparer, and Native Rust Game Client
cargo build --release -p rustxcraft-cli -p rustxcraft-prepare
cargo build --release -p rustxcraft-game

# Build the standalone GPUI Windows Desktop Launcher
cargo build --release --manifest-path launcher/Cargo.toml --bin rustxcraft-launcher

# Verify x64 PE machine headers & clean Windows system-DLL imports (no VCRUNTIME140.dll)
python tools/check_pe_arch.py x64 `
  target\release\rustxcraft.exe `
  target\release\rustxcraft-prepare.exe `
  target\release\rustxcraft-client.exe `
  launcher\target\release\rustxcraft-launcher.exe

python tools/check_imports.py --os windows `
  target\release\rustxcraft.exe `
  target\release\rustxcraft-prepare.exe `
  target\release\rustxcraft-client.exe `
  launcher\target\release\rustxcraft-launcher.exe
```

### Step 3 — Install Desktop Launcher (Optional Self-Installer)

`rustxcraft-launcher.exe` acts as a user-space installer when named `rustxcraft-launcher-setup.exe`:

```powershell
Copy-Item launcher\target\release\rustxcraft-launcher.exe target\release\rustxcraft-launcher-setup.exe
.\target\release\rustxcraft-launcher-setup.exe setup --quiet --desktop-shortcut

# Installs to %LOCALAPPDATA%\Programs\RustxCraft Launcher\rustxcraft-launcher.exe
# Clean uninstall later:
# & "$env:LOCALAPPDATA\Programs\RustxCraft Launcher\rustxcraft-launcher.exe" uninstall --quiet --remove-data
```

### Step 4 — Bootstrap Mojang Files & Launch

```powershell
# Download official Mojang 26.3 files + prepare engine resources + clean temp Java
.\target\release\rustxcraft.exe bootstrap --repo-root . --cleanup-java
.\target\release\rustxcraft.exe check --repo-root .

# Option A: Play Single-Player / LAN / online-mode=false server via Offline Profile
.\target\release\rustxcraft.exe account add-offline DevTester
.\target\release\rustxcraft.exe launch --repo-root . --offline-name DevTester

# Option B: Connect via Microsoft Account (requires Azure app client ID)
$env:RUSTXCRAFT_MSA_CLIENT_ID = "<your-azure-app-client-id>"
.\target\release\rustxcraft.exe account sign-in
.\target\release\rustxcraft.exe launch --repo-root . --server play.example.net:25565

# Option C: Launch Interactive GPUI Windows Launcher
.\launcher\target\release\rustxcraft-launcher.exe
```

Optional: Import a `.starling` / `.zip` / `.hmod` pack via `.\target\release\rustxcraft.exe import .\pack.starling`, or export diagnostics via `.\target\release\rustxcraft.exe diagnostics --export-zip`.

---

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
