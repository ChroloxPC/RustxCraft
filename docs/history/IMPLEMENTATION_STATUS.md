# RustxCraft — Implementation Status

**Project:** RustxCraft  
**Creator / Developer:** Chrolo  
**Date:** 2026-12-13  

---

## Completed Capabilities

1. **Absolute Branding & Licensing Foundation ([LICENSE_PROVENANCE.md](LICENSE_PROVENANCE.md)):**
   - Complete elimination of legacy fork naming across `8,218` files and `411` renamed paths (`crates/rustxcraft-*`, `crates/cargo-rustxcraft-mod`, `rustxcraft-client`, `rustxcraft-launcher`, `rustxcraft-prepare`, `RUSTXCRAFT_*` env vars, workflows, packaging, docs, and fixtures).
   - Preserved all upstream **Horizon** (`LGPL-3.0-or-later` / `MIT`), `horizon-mixins` (`Copyright (c) 2026 levzzz`), third-party (`wgpu-hal`, `naga`, `libmimalloc-sys`, `DXC-NOTICE.txt`, `LICENSE-hugeicons.txt`, `LICENSE-pixelarticons.txt`), and clean-room **Starling** boundary documentation without copying any PolyForm-Shield-covered files.
   - Replaced legacy launcher emblem/icons with custom RustxCraft emblem (`logo/RustxCraft-Logo.png`, `packaging/icons/rustxcraft.ico`, `.icns`, `hicolor/*/apps/rustxcraft.png`, and `crates/rustxcraft-theme/icons/rustxcraft-64.png`).

2. **`crates/rustxcraft-resources` (Clean-Room Mojang Bootstrap, Java 25 & Importer):**
   - `lib.rs`: `bootstrap_and_prepare` (`force` + `already_prepared` cache short-circuit via `rustxcraft_prepare::check`) and `ensure_raw_minecraft`.
   - `pins.rs`: `research-lock.json` & Mojang `version_manifest_v2.json` parsing, SHA-1 verification, traversal-safe path validation.
   - `planner.rs` & `downloader.rs`: Unified download planner (`client.jar`, `server.jar`, `libraries`, Windows natives, Log4j config, `assetIndex`, deduplicated assets) with 16-worker `ureq` pool, backoff, cancellation, SHA-1 skip-if-valid, and atomic `.part` swap.
   - `java_bootstrap.rs` & `activation.rs`: Local JDK 25 + Microsoft Store runtime discovery, Mojang Java 25 acquisition + temporary cleanup, and atomic resource activation with `.rustxcraft-previous` recovery.
   - `importer.rs` & `windows_paths.rs`: Universal `.starling` / `.zip` / `.hmod` / `.hnmod` / `.png` classifier (`ResourcePack`, `DataPack`, `ShaderPack`, `World`, `Mod`, `NativeMod`, `PreparedResources`, `Skin`), manifest normalization (`horizon-resources.json` / `horizon-prepare.json` → `rustxcraft-resources.json` / `rustxcraft-prepare.json`), and `%APPDATA%\RustxCraft` / `%LOCALAPPDATA%\RustxCraft` discovery.

3. **`crates/rustxcraft-accounts` (Microsoft Auth & Offline Profiles):**
   - `auth.rs`: Microsoft OAuth 2.0 device-code flow (`consumers` tenant, `RUSTXCRAFT_MSA_CLIENT_ID`), Xbox Live, XSTS (`XErr`), Minecraft Services, mandatory `entitlements/mcstore` ownership verification, and profile loading.
   - `store.rs`: `SecretStore` (`ChunkedCredentialStore`, `#[cfg(target_os = "windows")] WindowsCredentialBackend` via `CredReadW`/`CredWriteW`/`CredDeleteW`, `EncryptedFileStore` ChaCha20-Poly1305 fallback, `MemorySecretStore`).
   - `profiles.rs`: Distinct `Profile::Microsoft` and `Profile::Offline` (`1..=16` `[A-Za-z0-9_]`, v3 offline UUID via `rustxcraft-protocol`), atomic `accounts.json`, and typed `LaunchSession::Authenticated` vs `LaunchSession::Offline`.

4. **`crates/rustxcraft-cli`, Engine & GPUI Launcher Integration:**
   - `crates/rustxcraft-cli`: `rustxcraft` binary (`bootstrap`, `check`, `import`, `account`, `launch`, `diagnostics --export-zip <PATH>`) + `tests/engine_compat.rs`.
   - `launcher/` (`rustxcraft-launcher`): Integrated `rustxcraft-resources`, `rustxcraft-accounts`, `offline_profiles.rs`, automatic Mojang raw bootstrap for offline profiles, Glass & Blocky UI profile controls, and RustxCraft / Chrolo branding.
   - Repaired upstream mod test archives (`coords_hud-0.1.0.hmod`, `cozy-1.0.0.hpack`, `glow-1.0.0.hshader`), minisign fixtures, WASM export byte arrays (`rustxcraft_layout`, `rustxcraft_in`, `rustxcraft_hook`), `[u8; N]` byte markers (`MARK`, `CAPABILITY`), prost enum casing (`GpuSource::Rustxcraft`, `WarningCode::ServerNotRustxcraft`), and Horizon hex/UUID test fixtures in `rustxcraft-protocol`.

   - Added `rustxcraft-launcher-setup.exe` packaging, Windows quiet install/uninstall smoke check (`setup --quiet` / `uninstall --quiet`), `SHA256SUMS.txt`, and license notice staging (`LICENSE_PROVENANCE.md`, `DXC-NOTICE.txt`, `HORIZON_MIXINS_LICENSE`) to `.github/workflows/rustxcraft-windows.yml`.

---

## Remaining Blockers

1. **GitHub Actions Private-Repo Billing/Spending Limit:** Post-rebrand CI Run `49135504587` (`e73cc6a2`) did not start (`1s`-`2s`, zero steps executed: `The job was not started because recent account payments have failed or your spending limit needs to be increased`). Post-rebrand Windows MSVC compilation (`rustxcraft.exe`, `rustxcraft-prepare.exe`, `rustxcraft-client.exe`, `rustxcraft-launcher.exe`, `rustxcraft-launcher-setup.exe`), quiet setup/uninstall smoke, and `white-list=false` offline multiplayer validation remain blocked on external billing resolution.
2. **Host OS Limits (`aarch64-linux-android`):** Native `x86_64-pc-windows-msvc` linking, `rustxcraft-dualsense` (`libudev`), and `launcher/` (`trash` crate missing `android` platform module) cannot be built/executed directly on this Android Termux host.
3. **Physical Windows 10/11 GPU Desktop Tests (Not Release-Ready Until Verified):** Interactive GPUI launcher startup & first-run bootstrap UI, hardware DX12/Vulkan GPU world rendering & gameplay, live Microsoft browser device-code auth (`RUSTXCRAFT_MSA_CLIENT_ID`), Windows Credential Manager token persistence, and external `online-mode=true` / `online-mode=false` server connections require a physical Windows PC.
