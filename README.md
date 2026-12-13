<div align="center">
  <img src="logo/RustxCraft-Logo.png" alt="RustxCraft logo" width="160" />
  <h1>RustxCraft</h1>
  <p><strong>Minecraft: Java Edition 26.3, rewritten in Rust for Windows.</strong></p>
  <p>Native client, GPUI launcher, Mojang resource bootstrapper, and cracked vanilla server play.</p>
  <p>Created by <a href="https://github.com/ChroloxPC"><strong>Chrolo</strong></a></p>
</div>

[![Release](https://img.shields.io/badge/v1.0.0--beta.1-Test%20Beta-f59e0b)](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1)
[![Windows x64](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078d4)](https://github.com/ChroloxPC/RustxCraft/releases)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%20Edition%2026.3-2ea043)](docs/native-client.md)
[![License](https://img.shields.io/badge/License-MIT%20%2B%20LGPL--3.0-orange)](LICENSE)

**Download:** [v1.0.0-beta.1](https://github.com/ChroloxPC/RustxCraft/releases/tag/v1.0.0-beta.1) · **Site:** [chroloxpc.github.io/RustxCraft](https://chroloxpc.github.io/RustxCraft/)

---

## Visual Showcase & Engine Tweaks

<p align="center">
  <img src="site/assets/images/launcher-ui-showcase.png" alt="RustxCraft Windows 11 GPUI Desktop Launcher" width="880" />
</p>

### Performance, GPU Culling & Allocator Tweaks

<p align="center">
  <img src="site/assets/images/tweaks-performance.png" alt="Real In-Engine Leaf Culling Benchmark (129 FPS vs 195 FPS) and Engine Tweaks" width="880" />
</p>

<p align="center">
  <img src="site/assets/images/video-settings-panel.png" alt="RustxCraft In-Engine Video Settings Screen and 5 Presets" width="880" />
</p>

### Mojang Bootstrap & Multiplayer Architecture

<p align="center">
  <img src="site/assets/images/multiplayer-gameplay.png" alt="Mojang Public CDN Download, JDK 25 Prep, and Cracked/Online Multiplayer" width="880" />
</p>

## Features

- **Native Rust engine** — no JVM while playing.
- **DX12, Vulkan 1.2+, or OpenGL** rendering with wgpu.
- **GPUI desktop launcher** with worlds, multiplayer, mods, packs, and settings.
- **Cracked vanilla servers** — join `online-mode=false` servers without a Microsoft account.
- **Microsoft account sign-in** for supported online-mode servers.
- **Mojang bootstrap** downloads and verifies official Minecraft files from public CDN endpoints.
- **Resource preparation** with temporary Java 25 and automatic cleanup.
- **Portable Windows bundle** plus a user-space launcher installer.
- **Mods and packs:** `.hmod`, `.hshader`, `.zip`, and `.starling` imports.
- **Graphics controls:** GPU culling, dynamic resolution, FXAA/TAA, LOD, dynamic lights, and presets.

## Downloads

| File | Use |
| --- | --- |
| `RustxCraft-v1.0.0-beta.1-Windows-x64.zip` | **Recommended:** complete portable bundle with client, launcher, CLI, preparer, installer, DXC, and notices. |
| `rustxcraft-launcher-setup.exe` | Installs only the GPUI launcher. |
| `SHA256SUMS.txt` | Release checksums. |

> The launcher installer alone does not include the game client or resource preparer. Use the full ZIP for the complete beta.

## Requirements

- Windows 10 or 11, 64-bit
- DX12, Vulkan 1.2+, or OpenGL GPU
- 4 GB+ RAM; 2 GB+ free disk space
- JDK 25 for first-run resource preparation, or let bootstrap fetch a temporary runtime
- Microsoft account only for online-mode servers; not required for cracked vanilla servers

## Run

Extract the full ZIP, then run either:

```powershell
# Prepare official Minecraft resources and launch through the CLI
.\rustxcraft.exe bootstrap --cleanup-java
.\rustxcraft.exe account add-offline Chrolo
.\rustxcraft.exe launch --offline-name Chrolo

# Or open the desktop launcher
.\rustxcraft-launcher.exe
```

For the launcher-only installer:

```powershell
.\rustxcraft-launcher-setup.exe setup --quiet --desktop-shortcut
```

The launcher can also reuse Minecraft 26.3 files from supported existing launchers, including the official launcher, Prism, MultiMC, Modrinth App, ATLauncher, GDLauncher, and Dawn Client.

## Multiplayer (Over the Internet & Local)

- **Join any internet cracked vanilla (`online-mode=false`) server:** No Microsoft account required (`.\rustxcraft.exe launch --offline-name Chrolo --server play.example.net:25565`).
- **Play privately with far-away internet friends:** Host runs `rustxcraft-client.exe --dedicated` (`online-mode=false`) and shares either a port-forwarded `IP:25565` or a free tunnel/VPN (`Playit.gg`, `Tailscale`, or `ZeroTier`).
- **Official online-mode servers:** Requires a Microsoft account that owns Minecraft: Java Edition.

Cracked vanilla servers skip Mojang authentication. Use a whitelist for private servers.

## Beta status

This is a **test beta**, not a finished release ([CI Run 49147708366](https://github.com/ChroloxPC/RustxCraft/actions/runs/49147708366) — 5/5 Windows jobs passed).

- Windows x64 static-CRT builds, live Mojang 26.3 bootstrap, `1047` launcher unit tests, single-player (`49` chunks / `17` frames), offline-mode dedicated server play, and installer smoke checks are verified.
- Physical Windows 11 desktop GPUI interaction, hardware GPU DX12/Vulkan frames, and live Microsoft OAuth sign-in await physical-PC validation.

## Documentation

- [Launcher guide](launcher/README.md)
- [Graphics settings](docs/graphics.md)
- [Build from source](docs/native-client.md)
- [Security policy](SECURITY.md)
- [Contributing](CONTRIBUTING.md)
- [Project history and implementation notes](docs/history/)

## Contributors & credits

| Contributor | Role |
| --- | --- |
| **[Chrolo](https://github.com/ChroloxPC)** | Creator and maintainer; RustxCraft bootstrap, accounts, CLI, Windows packaging, and project integration. |
| **[Ludovic Marie](https://lu4ovic.com) and the Horizon developers & contributors** | Foundational Rust Minecraft engine, wgpu renderer, multiplayer, mod host, and GPUI launcher base. |
| **Starling developers & contributors** | Architectural inspiration for resource bootstrapping, temporary Java cleanup, archive importing, and offline-profile UX. RustxCraft implementations are clean-room. |
| **Claude (Fable 5.2)** | AI development assistant for implementation, documentation, and project refinement. |
| **Open-source communities** | wgpu, naga, gpui-fast, mimalloc, DXC, Hugeicons, and Pixelarticons. |

See [CREDITS.md](CREDITS.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## License

- Original RustxCraft crates, documentation, and showcase site: **MIT**.
- Horizon-derived engine and launcher code: **LGPL-3.0-or-later**; earlier MIT files and third-party notices are preserved in `LICENSES/`.

---

<sub>Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft.</sub>
