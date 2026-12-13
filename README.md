<div align="center">
  <img src="logo/RustxCraft-Logo.png" alt="RustxCraft Logo" width="168" />
  <h1>RustxCraft</h1>
  <p><strong>Minecraft: Java Edition 26.3, rewritten in pure Rust for Windows 11 x64.</strong></p>
  <p>Zero-JVM Rust engine · Native GPUI launcher · Public Mojang CDN bootstrap · Cracked vanilla &amp; Microsoft multiplayer</p>
  <p>Created by <a href="https://github.com/ChroloxPC"><strong>Chrolo</strong></a></p>

[![Release v1.0.0-beta.1](https://img.shields.io/badge/Release-v1.0.0--beta.1%20(Test)-f59e0b?style=for-the-badge&logo=github&logoColor=white)](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)
[![Windows CI](https://img.shields.io/badge/Windows%20x64%20CI-5%2F5%20Passing-2ea043?style=for-the-badge&logo=githubactions&logoColor=white)](https://github.com/ChroloxPC/RustxCraft/actions/runs/49147708366)
[![GitHub Pages](https://img.shields.io/badge/Showcase%20Site-Live-ea6324?style=for-the-badge&logo=githubpages&logoColor=white)](https://chroloxpc.github.io/RustxCraft/)
[![Minecraft 26.3](https://img.shields.io/badge/Minecraft-Java%2026.3-38bdf8?style=for-the-badge)](docs/native-client.md)
[![License](https://img.shields.io/badge/License-MIT%20%2B%20LGPL--3.0-orange?style=for-the-badge)](LICENSE)

[Download v1.0.0-beta.1](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1) · [Live Showcase Page](https://chroloxpc.github.io/RustxCraft/) · [Features](#features) · [Tweaks & Visuals](#visual-showcase--engine-tweaks) · [How It Works](#how-rustxcraft-works) · [Install & Play](#quick-start) · [Rust Internals](#inside-the-rust-engine)

</div>

---

## Features

- **Native Rust engine** — pure compiled Rust, zero JVM while playing.
- **DX12, Vulkan 1.2+, or OpenGL** rendering powered by `wgpu` (`dxcompiler.dll` bundled).
- **GPUI desktop launcher** with instances, worlds, multiplayer servers, mods, resource/shader packs, and diagnostics.
- **Cracked vanilla servers** — join `online-mode=false` internet and LAN servers without a Microsoft account.
- **Microsoft account sign-in** (Windows Credential Manager) for official `online-mode=true` servers.
- **Public Mojang CDN bootstrap** downloads and SHA-1 verifies official Minecraft `26.3` files automatically.
- **One-shot Java 25 prep** compiles engine resources with `--cleanup-java` auto-removal afterward.
- **Portable Windows bundle & quiet installer** (`+crt-static`, zero external `VCRUNTIME140.dll`).
- **Mods, packs & shaders:** `.hmod`, `.hshader`, `.zip`, and `.starling` archive imports.
- **Performance & graphics tweaks:** `+51%` FPS leaf culling, hardware GPU culling, `mimalloc` zero-GC heap, dynamic resolution, FXAA/TAA, LOD, HDR, and 5 presets.

---

## Visual Showcase & Engine Tweaks

<table>
  <tr>
    <td width="50%" align="center">
      <a href="site/assets/images/launcher-ui-showcase.png">
        <img src="site/assets/images/launcher-ui-showcase.png" alt="RustxCraft Windows 11 GPUI Desktop Launcher" />
      </a>
      <br />
      <strong>Native GPUI Desktop Launcher</strong><br />
      <sub>Static-CRT UI with instances, real captures, server quick-join &amp; user-space setup</sub>
    </td>
    <td width="50%" align="center">
      <a href="site/assets/images/tweaks-performance.png">
        <img src="site/assets/images/tweaks-performance.png" alt="Leaf Culling FPS Benchmark (129 FPS vs 195 FPS) and Engine Tweaks" />
      </a>
      <br />
      <strong>Engine Tweaks (+51% FPS Leaf Culling)</strong><br />
      <sub>Real in-engine benchmark + GPU culling, Mailbox pacing &amp; mimalloc</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="site/assets/images/video-settings-panel.png">
        <img src="site/assets/images/video-settings-panel.png" alt="In-Engine Video Settings Screen and 5 Presets" />
      </a>
      <br />
      <strong>In-Engine Video Settings &amp; 5 Presets</strong><br />
      <sub>Searchable options, live frame-cost meters, HDR, dynamic lights &amp; shaders</sub>
    </td>
    <td width="50%" align="center">
      <a href="site/assets/images/multiplayer-gameplay.png">
        <img src="site/assets/images/multiplayer-gameplay.png" alt="Real Multiplayer Capture and Mojang Resource Flow" />
      </a>
      <br />
      <strong>Cracked &amp; Official Multiplayer</strong><br />
      <sub>Vanilla 26.3 protocol verified in CI single-player &amp; dedicated server tests</sub>
    </td>
  </tr>
</table>

<details>
<summary><strong>Explore Full Tweak &amp; Graphics Capabilities</strong></summary>

- **Graphics Backends & Pacing:** DirectX 12 (`dxcompiler.dll` bundled), Vulkan 1.2+, OpenGL, 7-image tear-free Mailbox swapchain, and HDR calibration.
- **Culling & LOD:** Hardware GPU Culling (`Auto`/`On`), Cave Culling, Leaf Culling (`Off`/`Hollow`/`Solid`), Async Entity/Particle Culling, Block-Entity Caches, and LOD Far Detail (`64`/`128`).
- **Visual Extras:** 5 presets (`Full Performance` → `Ultra`), Dynamic Resolution, FXAA/TAA, Better Grass, Fullbright, Dynamic Lights, Opaque Ice, `.hshader` & classic `shaders/` packs.
- **Memory & Windows Build Tweaks:** Zero-GC `mimalloc`, optional `windows-segment-heap`, live `rustxcraft-ctl memory` telemetry, Battery Mode pool scaling, and `+crt-static` builds requiring zero VC++ Redistributable.

</details>

---

## How RustxCraft Works

<p align="center">
  <img src="site/assets/images/how-rustxcraft-works.jpg" alt="How RustxCraft Works: Mojang CDN -> JDK 25 Prep -> Online / Cracked Profiles -> Rust wgpu Engine -> Gameplay" width="920" />
</p>

1. **Mojang Public CDN (`rustxcraft-resources`):** Downloads official Minecraft `26.3` manifests, JARs, libraries, and assets across 16 parallel streams with SHA-1 verification and atomic rollback — or reuses your existing `.minecraft`, Prism, MultiMC, Modrinth, ATLauncher, GDLauncher, or Dawn install.
2. **One-Shot Java 25 Prep (`rustxcraft-prepare`):** Uses local JDK 25 (or fetches a temporary runtime) to compile resources into `rustxcraft-data.bin`, then removes temporary Java with `--cleanup-java`. Zero JVM runs while you play.
3. **Dual Profile Architecture (`rustxcraft-accounts`):**
   - **Offline / Cracked Vanilla Profiles:** Uses `--name <Player>` (no `--session-file`) for single-player, LAN, and `online-mode=false` internet servers without needing a purchased Microsoft account.
   - **Microsoft Account Profiles:** Full OAuth device-code + `entitlements/mcstore` verification stored chunked in Windows Credential Manager for official `online-mode=true` servers.
4. **Native `wgpu` Rust Engine (`rustxcraft-client.exe`):** Renders Minecraft `26.3` natively over **DirectX 12**, **Vulkan 1.2+**, or **OpenGL** with custom **`mimalloc`** memory management and built-in hardware GPU/world culling.

---

## Downloads & Requirements

### Release Assets (`v1.0.0-beta.1`)

| File | Purpose |
| :--- | :--- |
| **[`RustxCraft-v1.0.0-beta.1-Windows-x64.zip`](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)** | **Recommended:** Complete portable Windows x64 bundle (`rustxcraft-client.exe`, `rustxcraft-launcher.exe`, `rustxcraft.exe`, `rustxcraft-prepare.exe`, `rustxcraft-launcher-setup.exe`, `dxcompiler.dll`, licenses, `SHA256SUMS.txt`). |
| **[`rustxcraft-launcher-setup.exe`](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)** | Standalone user-space installer for `rustxcraft-launcher.exe` only. |
| **[`SHA256SUMS.txt`](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)** | SHA-256 verification hashes. |

### System Requirements

- **OS:** Windows 10 or Windows 11 (64-bit `x86_64`) — no external VC++ Redistributable needed.
- **GPU:** DirectX 12, Vulkan 1.2+, or OpenGL capable GPU.
- **Memory / Disk:** 4 GB+ RAM (8 GB recommended) and 2 GB+ free disk space.
- **JDK 25:** `javac` + `java` for initial resource preparation (or let `bootstrap --cleanup-java` manage a temporary runtime automatically).
- **Accounts:** Microsoft Account only required for official `online-mode=true` servers — **not** needed for single-player or cracked (`online-mode=false`) vanilla servers.

---

## Quick Start

Extract `RustxCraft-v1.0.0-beta.1-Windows-x64.zip` into a folder and run in PowerShell:

```powershell
# 1. Fetch official Mojang 26.3 resources, build engine data & remove temporary Java
.\rustxcraft.exe bootstrap --cleanup-java

# 2. Create an offline profile and launch (add --server ip:port to join a multiplayer server)
.\rustxcraft.exe account add-offline Chrolo
.\rustxcraft.exe launch --offline-name Chrolo

# Or open the native GPUI desktop launcher
.\rustxcraft-launcher.exe
```

Optional quiet installer for the desktop launcher alone:

```powershell
.\rustxcraft-launcher-setup.exe setup --quiet --desktop-shortcut
```

---

## Playing With Friends Over the Internet

- **Join any internet cracked (`online-mode=false`) server:**
  ```powershell
  .\rustxcraft.exe launch --offline-name YourName --server play.example.net:25565
  ```
- **Host a private world for far-away friends:**
  1. Host starts the built-in Rust dedicated server (`eula=true`, `online-mode=false`):
     ```powershell
     .\rustxcraft-client.exe --resources "$env:APPDATA\RustxCraft\resources\26.3" --game-dir .\server --dedicated --nogui --port 25565
     ```
  2. Share access over the internet via router port-forwarding (TCP `25565`) or a free tunnel/mesh VPN (`Playit.gg`, `Tailscale`, or `ZeroTier`).
  3. Each friend joins with their own `--offline-name` and `--server <host-ip:port>` (or in-game **Multiplayer → Direct Connection**).

*(Cracked/offline servers skip Mojang authentication — enable `white-list=true` on private servers.)*

---

## Beta Status & Verification

This is a **test beta** ([Windows CI Run 49147708366](https://github.com/ChroloxPC/RustxCraft/actions/runs/49147708366) — **5/5 jobs passing**):

- **Verified in CI (`windows-latest`):** Static-CRT PE x64 compilation (`rustxcraft.exe`, `rustxcraft-prepare.exe`, `rustxcraft-client.exe`, `rustxcraft-launcher.exe`), `Checks & Live Mojang Bootstrap` (`77` crate tests), `launcher --lib` (`1047` passed, `0` failed) + `7` integration suites, `setup --quiet` / `uninstall --quiet` smoke, and offscreen single-player + dedicated offline multiplayer.
- **Pending physical Windows 11 validation:** Interactive desktop GPUI navigation, physical DX12/Vulkan GPU rendering, and live Microsoft OAuth device-code sign-in.

---

## Inside the Rust Engine

<table>
  <tr>
    <td width="50%" align="center">
      <a href="site/assets/images/rust-wgpu-pipeline.jpg">
        <img src="site/assets/images/rust-wgpu-pipeline.jpg" alt="Rust wgpu Render Pipeline: Voxel Chunks -> GPU & Leaf Culling -> Naga/wgpu -> DX12/Vulkan/OpenGL -> 7-Image Mailbox" />
      </a>
      <br />
      <strong>Rust <code>wgpu</code> Render &amp; Culling Pipeline</strong><br />
      <sub><code>rustxcraft-client-render</code> filters chunks through hardware GPU &amp; leaf culling (<code>+51% FPS</code>), compiles shaders via <code>naga</code>, and presents over DX12, Vulkan 1.2+, or OpenGL with a 7-image Mailbox swapchain.</sub>
    </td>
    <td width="50%" align="center">
      <a href="site/assets/images/rust-zero-gc-memory.jpg">
        <img src="site/assets/images/rust-zero-gc-memory.jpg" alt="Zero-GC Rust Memory & Static CRT: mimalloc + Segment Heap + rustxcraft-ctl -> Client, Launcher, CLI & Prepare EXEs" />
      </a>
      <br />
      <strong>Zero-GC Rust Memory &amp; Static-CRT Binaries</strong><br />
      <sub>Replaces JVM stop-the-world pauses with <code>mimalloc</code> + Windows Segment Heap, live <code>rustxcraft-ctl memory</code> telemetry, and 4 standalone <code>+crt-static</code> Windows 11 x64 executables.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="site/assets/images/rust-wasm-mods-shaders.jpg">
        <img src="site/assets/images/rust-wasm-mods-shaders.jpg" alt="Sandboxed Mods & Shaders: .hmod, .hshader, .starling, .zip -> Wasmtime & Cranelift JIT + Naga GLSL -> Dynamic Lights & HDR" />
      </a>
      <br />
      <strong>Sandboxed WASM Mods &amp; Shader Packs</strong><br />
      <sub><code>rustxcraft-mod-wasm</code> executes <code>.hmod</code> modules safely inside <code>wasmtime</code> + Cranelift JIT, while <code>rustxcraft-shaders</code> &amp; <code>naga</code> translate <code>.hshader</code>/<code>.zip</code>/<code>.starling</code> packs into HDR &amp; dynamic lighting.</sub>
    </td>
    <td width="50%" align="center">
      <a href="site/assets/images/rust-multiplayer-architecture.jpg">
        <img src="site/assets/images/rust-multiplayer-architecture.jpg" alt="Rust Multiplayer Architecture: Microsoft OAuth CredMan & Offline Profiles -> Rust Server Protocol 26.3 TCP 25565 -> Dedicated & Direct" />
      </a>
      <br />
      <strong>Rust Dedicated Server &amp; Dual-Mode Protocol</strong><br />
      <sub><code>rustxcraft-server</code> &amp; <code>rustxcraft-protocol</code> serve native Minecraft 26.3 worlds over TCP <code>25565</code>, isolating Windows Credential Manager OAuth (<code>online-mode=true</code>) from cracked/LAN offline profiles.</sub>
    </td>
  </tr>
</table>

---

## Documentation

- [Launcher Guide](launcher/README.md) · [Graphics & Video Settings](docs/graphics.md) · [Memory Telemetry](docs/memory.md) · [Build From Source](docs/native-client.md)
- [Architecture](RUSTXCRAFT_ARCHITECTURE.md) · [Resource Pipeline](GAME_RESOURCE_PIPELINE.md) · [Security Policy](SECURITY.md) · [Contributing](CONTRIBUTING.md)

---

## Contributors & Credits

| Contributor | Role |
| :--- | :--- |
| **[Chrolo](https://github.com/ChroloxPC)** | Creator & maintainer; clean-room Mojang bootstrapper, account manager, CLI, Windows packaging, showcase site, and integration. |
| **[Ludovic Marie](https://lu4ovic.com) and Horizon developers & contributors** | Foundational Rust Minecraft engine, `wgpu` renderer, multiplayer networking, mod host, and GPUI launcher base. |
| **Starling developers & contributors** | Architectural inspiration for Mojang resource bootstrapping, temporary Java cleanup, archive import, and offline-profile separation (implemented clean-room). |
| **Claude (Fable 5.2)** | AI development assistant for implementation, documentation, and engineering polish. |
| **Open-source communities** | `wgpu`, `naga`, `gpui-fast`, `mimalloc`, Microsoft DXC, Hugeicons, and Pixelarticons. |

See [CREDITS.md](CREDITS.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## License

- **Original RustxCraft crates, documentation & showcase site:** [MIT License](LICENSE) (`crates/rustxcraft-resources`, `crates/rustxcraft-accounts`, `crates/rustxcraft-cli`, `site/`).
- **Upstream Horizon engine & launcher base:** GNU **LGPL-3.0-or-later** ([LICENSES/LGPL-3.0.txt](LICENSES/LGPL-3.0.txt) + [LICENSES/GPL-3.0.txt](LICENSES/GPL-3.0.txt)); pre-transition MIT files ([LICENSES/MIT.txt](LICENSES/MIT.txt)) and third-party crate licenses are preserved verbatim.

---

<sub>Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft.</sub>
