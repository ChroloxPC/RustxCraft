# RustxCraft — Starling & RustxCraft Feature Parity Matrix

**Project:** RustxCraft  
**Creator / Developer:** Chrolo  
**Date:** 2026-12-13  

---

## 1. Core Capabilities Comparison

| Feature | RustxCraft Upstream | Starling Upstream | RustxCraft Status | Implementation Location |
|---|---|---|---|---|
| **Minecraft 26.3 Rust Engine** | Yes (Windows/macOS/Linux, DX12/Vulkan/GL) | Android port (`horizon-client`) | **Retained** | `crates/rustxcraft-client`, `crates/rustxcraft-server`, `crates/rustxcraft-world`, `crates/rustxcraft-protocol` |
| **Mojang Official Bootstrap (Client + Server + Libs + Assets)** | Launcher-only (`mojang.rs`), gated behind MS owner | In-client (`starling-account/files.rs`), unlocked | **Implemented (Clean-Room)** | `crates/rustxcraft-resources` (`pins.rs`, `planner.rs`, `downloader.rs`), `launcher/src/cli.rs` (`bootstrap`) |
| **Temporary Java 25 Runtime + Cleanup** | Launcher downloads Mojang JRE permanently | Downloads Android JRE, deletes after prepare | **Implemented (Windows)** | `crates/rustxcraft-resources/src/java_bootstrap.rs` |
| **Atomic Resource Activation & Rollback** | Direct write to `.local/rustxcraft-client/<v>` | `.starling-previous` atomic swap + recovery | **Implemented** | `crates/rustxcraft-resources/src/activation.rs` |
| **Raw Mojang Download Pruning** | Keeps raw launcher files | Deletes raw downloads once loaded | **Implemented (Optional `--prune-raw`)** | `crates/rustxcraft-resources/src/activation.rs` |
| **`.starling` Universal Archive Import & Classification** | Separate modpack/instance importers | `import.rs` classifies `.starling`/`.zip`/`.png` | **Implemented + Normalized** | `crates/rustxcraft-resources/src/importer.rs` (normalizes `horizon-resources.json` → `rustxcraft-resources.json`) |
| **Microsoft Device-Code Auth + Ownership Check** | `launcher/src/account.rs` + Windows CredMan | `crates/starling-account/src/lib.rs` | **Implemented (Windows CredMan)** | `crates/rustxcraft-accounts` (`auth.rs`, `store.rs`) + `launcher/src/account.rs` |
| **Offline Profiles** | Removed (`--developer-single-player` only) | `Player::Offline(name)` | **Implemented (CLI + Glass & Blocky GPUI)** | `crates/rustxcraft-accounts/src/profiles.rs`, `launcher/src/offline_profiles.rs`, `switch_page.rs`, `glass_account.rs`, `blocks_settings.rs`, `owner_page.rs` |
| **Offline-Mode (`online-mode=false`) Multiplayer & LAN** | Blocked by launcher owner gate + `--developer-single-player` | Supported (`net.rs` skips `joinServer` when `should_authenticate=false`) | **Enabled for Offline Profiles** | `crates/rustxcraft-cli`, `launcher/src/backend/developer_play.rs`, `developer_play.rs`, `launcher_play.rs`, `home.rs`, `glass_home.rs`, `glass_home_lists.rs`, `owner_page.rs` |
| **Server Lists, Direct Connect, LAN** | Implemented | Implemented | **Retained** | `crates/rustxcraft-client/src/multiplayer.rs`, `launcher/src/server_list.rs`, `servers_page.rs` |
| **Resource Packs, Shader Packs, Mods** | Implemented (`wgpu` + `naga` + native/WASM mods) | Implemented (native `.hmod` + packs + shaders) | **Retained + `.starling` import** | `crates/rustxcraft-shaders`, `rustxcraft-mod-host`, `launcher/src/packs_page.rs`, `rustxcraft-resources::importer` |
| **Diagnostics & Recovery** | `rustxcraft-prepare --check` + launcher diagnostics | Diagnostics activity | **Implemented** | `crates/rustxcraft-cli` (`diagnostics`), `rustxcraft-prepare::check` |

## 2. Intentionally Excluded Platform-Specific Items

- **Android Turnip/custom Vulkan driver loader (`gpu_drivers.rs`)** — Android-only; Windows uses native DX12/Vulkan drivers via `wgpu`.
- **Android touch control overlays & APK `prepare-kit.zip` (`libstarling_java.so`)** — Android-only; Windows uses native desktop input and `rustxcraft-prepare` directly.
- **Ely.by third-party auth (`starling-account/src/ely.rs`)** — Excluded by scope; RustxCraft standardizes on official Microsoft accounts (online-mode) and explicit Offline Profiles (offline-mode/LAN).
