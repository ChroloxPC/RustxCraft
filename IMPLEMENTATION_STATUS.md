# RustxCraft — Implementation Status

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**Date:** 2026-12-13  

---

## Completed Capabilities

1. **Repository & Provenance Foundation (`LICENSE_PROVENANCE.md`):**
   - Initialized `/data/user/0/ai.antigem/files/home/RustxCraft` from `sparker2k9/Kurizon` (`01340c10`, `LGPL-3.0-or-later` / `MIT`), preserving upstream engine crates, `kurizon-prepare`, `launcher`, `third_party/`, and license notices.
   - Completed clean-room research of `starling-client/starling` (`f7104d9e49`, `PolyForm Shield 1.0.0 + Starling Additional Terms 1.0`) without copying any PolyForm-Shield-covered files.

2. **`crates/rustxcraft-resources` (Phase 2 — Clean-Room Resource Bootstrap & Importer):**
   - `lib.rs`: Added `bootstrap_and_prepare` (`force` flag + `already_prepared` cache short-circuit via `kurizon_prepare::check`) and `ensure_raw_minecraft` (unblocked Mojang download helper for launcher offline preparation flows).
   - `pins.rs`: `research-lock.json` & Mojang `version_manifest_v2.json` parsing, accepted SHA-1 verification, traversal-safe version/relative path validation.
   - `planner.rs`: Unified download planner for `client.jar`, `server.jar`, `libraries`, Windows/host native classifiers (`${arch}`), Log4j logging config, `assetIndex`, and deduplicated asset objects.
   - `downloader.rs`: 16-worker pooled `ureq` downloader with exponential backoff, `Retry-After` cap, cancellation (`AtomicBool`), SHA-1 + size skip-if-valid, atomic `.part` + `sync_all()` + rename.
   - `java_bootstrap.rs`: Local JDK/JRE + Microsoft Store Minecraft Launcher runtime discovery, Mojang `windows-x64` / `windows-arm64` runtime download aligned with `kurizon_prepare::java::minecraft_runtimes` (`<root>/<component>/<platform>/<component>`), temporary runtime pruning.
   - `activation.rs`: Atomic resource folder activation via `.rustxcraft-previous` backup and crash/interrupted-swap recovery, plus raw download pruning.
   - `importer.rs`: Clean-room universal `.starling` / `.zip` / `.hmod` / `.hnmod` / `.png` classifier, Zip-slip-safe installer (`ResourcePack`, `DataPack`, `ShaderPack`, `World`, `Mod`, `NativeMod`, `PreparedResources`, `Skin`), and manifest normalization (`horizon-resources.json` / `horizon-prepare.json` → `kurizon-resources.json` / `kurizon-prepare.json`).
   - `windows_paths.rs`: `%APPDATA%\RustxCraft`, `%LOCALAPPDATA%\RustxCraft`, and Windows/third-party Minecraft launcher discovery.

3. **`crates/rustxcraft-accounts` (Phase 3 — Accounts, Windows Credential Manager & Offline Profiles):**
   - `auth.rs`: Microsoft OAuth 2.0 device-code flow (`consumers` tenant), Xbox Live, XSTS (`XErr` messages), Minecraft Services (`launcher/login` + `login_with_xbox` fallback), mandatory `entitlements/mcstore` ownership verification, and profile loading.
   - `store.rs`: `SecretStore` abstraction with `ChunkedCredentialStore` (2560-byte cap chunking `<key>`, `<key>.1`, ... + tail cleanup), `#[cfg(target_os = "windows")] WindowsCredentialBackend` (`CredReadW`/`CredWriteW`/`CredDeleteW`), `EncryptedFileStore` (ChaCha20-Poly1305), and `MemorySecretStore`.
   - `profiles.rs`: Distinct `Profile::Microsoft` and `Profile::Offline` (`1..=16` `[A-Za-z0-9_]`, v3 offline UUID via `kurizon-protocol`), atomic `accounts.json` (zero secrets), and typed `LaunchSession::Authenticated` (`--session-file`) vs `LaunchSession::Offline` (`--name`).

4. **`crates/rustxcraft-cli`, Engine Integration & GPUI Launcher (Phase 4 & 5):**
   - `crates/rustxcraft-cli`: `rustxcraft` binary (`bootstrap`, `check`, `import`, `account`, `launch`, `diagnostics`) and `tests/engine_compat.rs` integration tests proving compatibility with `kurizon-prepare::check`, `kurizon-core::prepared_files` (`kurizon-data.bin`), `kurizon-assets::resource_source::ResourceRoot`, and `kurizon-protocol::crypto::offline_uuid` / `packets::login::Clientbound::Hello`.
   - `launcher/`: Integrated `rustxcraft-resources`, `rustxcraft-accounts`, `offline_profiles.rs`, CLI subcommands (`bootstrap`, `import-archive`, `account add-offline|select-offline|remove-offline`), automatic Mojang raw bootstrap for active offline profiles during `prepare_version`, offline profile UI in Glass (`glass_account.rs`, `glass_home.rs`, `glass_home_lists.rs`, `glass_settings.rs`) and Blocky (`blocks_settings.rs`, `home.rs`, `blocks_chrome.rs`, `switch_page.rs`, `owner_page.rs`, `titlebar.rs`), and RustxCraft / chrolo attribution.
   - `.github/workflows/rustxcraft-windows.yml` and `README.md`: Added Windows MSVC CI build/test pipeline (including `launcher/` compilation) and quick-start documentation.

---

## Remaining Host Blockers & Next Tasks

- **Host Blocker (Android Termux Build Environment):** This host (`aarch64-linux-android`) lacks `rustup`, `x86_64-pc-windows-msvc` / `x86_64-pc-windows-gnu` Rust target stdlibs, MSVC Build Tools / Windows SDK, Wayland/X11 desktop windowing deps for `launcher/` GPUI compilation, `libudev` (`hidapi` panics when running `cargo check -p kurizon-client --lib` on Android), and JDK 25 (`openjdk 21` is installed).
- **Next Tasks on a Windows Host or GitHub Actions (`windows-latest`):**
  1. Run `.github/workflows/rustxcraft-windows.yml` on `windows-latest` to compile and verify `launcher/` (`kurizon-launcher.exe`), `kurizon-client.exe`, `kurizon-prepare.exe`, `rustxcraft.exe`, and `WindowsCredentialBackend`.
  2. Run live end-to-end Mojang bootstrap + `kurizon-prepare` preparation with JDK 25 on Windows.
  3. Test live Microsoft device-code sign-in (`RUSTXCRAFT_MSA_CLIENT_ID`), Windows Credential Manager persistence, and live multiplayer sessions against both online-mode and `online-mode=false` servers.
