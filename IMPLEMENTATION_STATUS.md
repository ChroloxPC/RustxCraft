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
   - `lib.rs`: `bootstrap_and_prepare` (`force` flag + `already_prepared` cache short-circuit via `kurizon_prepare::check`) and `ensure_raw_minecraft` (Mojang resource download helper for launcher offline preparation flows).
   - `pins.rs`: `research-lock.json` & Mojang `version_manifest_v2.json` parsing, accepted SHA-1 verification, traversal-safe version/relative path validation.
   - `planner.rs`: Unified download planner for `client.jar`, `server.jar`, `libraries`, Windows/host native classifiers (`${arch}`), Log4j logging config, `assetIndex`, and deduplicated asset objects.
   - `downloader.rs`: 16-worker pooled `ureq` downloader with exponential backoff, `Retry-After` cap, cancellation (`AtomicBool`), SHA-1 + size skip-if-valid, atomic `.part` + `sync_all()` + rename.
   - `java_bootstrap.rs`: Local JDK/JRE + Microsoft Store Minecraft Launcher runtime discovery, Mojang `windows-x64` / `windows-arm64` runtime download aligned with `kurizon_prepare::java::minecraft_runtimes`, temporary runtime pruning.
   - `activation.rs`: Atomic resource folder activation via `.rustxcraft-previous` backup and crash/interrupted-swap recovery, plus raw download pruning.
   - `importer.rs`: Clean-room universal `.starling` / `.zip` / `.hmod` / `.hnmod` / `.png` classifier, Zip-slip-safe installer (`ResourcePack`, `DataPack`, `ShaderPack`, `World`, `Mod`, `NativeMod`, `PreparedResources`, `Skin`), and manifest normalization (`horizon-resources.json` / `horizon-prepare.json` → `kurizon-resources.json` / `kurizon-prepare.json`).
   - `windows_paths.rs`: `%APPDATA%\RustxCraft`, `%LOCALAPPDATA%\RustxCraft`, and Windows/third-party Minecraft launcher discovery.

3. **`crates/rustxcraft-accounts` (Phase 3 — Accounts, Windows Credential Manager & Offline Profiles):**
   - `auth.rs`: Microsoft OAuth 2.0 device-code flow (`consumers` tenant), Xbox Live, XSTS (`XErr` messages), Minecraft Services (`launcher/login` + `login_with_xbox` fallback), mandatory `entitlements/mcstore` ownership verification, and profile loading.
   - `store.rs`: `SecretStore` abstraction with `ChunkedCredentialStore` (2560-byte chunking + tail cleanup), `#[cfg(target_os = "windows")] WindowsCredentialBackend` (`CredReadW`/`CredWriteW`/`CredDeleteW`, verified in PE imports of `rustxcraft.exe`), `EncryptedFileStore` (ChaCha20-Poly1305), and `MemorySecretStore`.
   - `profiles.rs`: Distinct `Profile::Microsoft` and `Profile::Offline` (`1..=16` `[A-Za-z0-9_]`, v3 offline UUID via `kurizon-protocol`), atomic `accounts.json` (zero secrets), and typed `LaunchSession::Authenticated` (`--session-file`) vs `LaunchSession::Offline` (`--name`).

4. **`crates/rustxcraft-cli`, Engine Integration & GPUI Launcher (Phase 4 & 5):**
   - `crates/rustxcraft-cli`: `rustxcraft` binary (`bootstrap`, `check`, `import`, `account`, `launch`, `diagnostics --export-zip <PATH>`) and `tests/engine_compat.rs` integration proofs against `kurizon-prepare::check`, `kurizon-core::prepared_files` (`kurizon-data.bin`), `kurizon-assets::resource_source::ResourceRoot`, and `kurizon-protocol` offline UUID/login.
   - `launcher/`: Integrated `rustxcraft-resources`, `rustxcraft-accounts`, `offline_profiles.rs`, CLI subcommands (`bootstrap`, `import-archive`, `account add-offline|select-offline|remove-offline`), automatic Mojang raw bootstrap for active offline profiles during `prepare_version`, offline profile UI in Glass (`glass_account.rs`, `glass_home.rs`, `glass_home_lists.rs`, `glass_settings.rs`) and Blocky (`blocks_settings.rs`, `home.rs`, `blocks_chrome.rs`, `switch_page.rs`, `owner_page.rs`, `titlebar.rs`), and RustxCraft / chrolo attribution.
   - Repaired upstream Kurizon test fixture defects discovered during Windows CI validation: corrupted UTF-8 binary archives in `crates/kurizon-mod-package/tests/index/`, legacy `horizon_*` WASM export literals in `launcher/src/native_mods/package.rs`, `launcher/src/browser/kurizon/auto/tests.rs`, and `crates/kurizon-mod-wasm/src/lib.rs`, Windows backslash assertion in `launcher/src/native_mods/registry_generate.rs`, and `.gitattributes` binary rules.

---

## Verified Windows CI & Runtime Milestones

- **Windows x64 Builds & Tests (GitHub Actions Run `49121666459`):**
  - `rustxcraft.exe` (`5,027,840` B, SHA-256 `1eba402aeb80772b3435efcaac12d9171fbfcb53c77c8b510ff4b1a0a7e372fc`): Built, tested, and verified on Windows x64 (`+crt-static`, 7 Windows system DLLs only via REA `inspect_pe_imports`, including `advapi32.dll` `CredReadW`/`CredWriteW`/`CredDeleteW`).
  - `kurizon-prepare.exe` (`2,313,728` B, SHA-256 `e54e54b7b77c5cd8e627d88d74724dc990ab16945af78caefea6929d9d970464`): Built, tested, and ran live Mojang `26.3` download + Temurin JDK 25 export in `46.8 s`.
  - `kurizon-client.exe` (`166,452,224` B, SHA-256 `83789abd0d24dde84a1426d167a11677a8db025bbfdf36e542f306a6101bee98`): Built on Windows x64 and verified with `check_pe_arch.py x64` & `check_imports.py`.
  - `kurizon-launcher.exe` (`85,425,664` B, SHA-256 `7f8ab45c48f222dd2529115d13be899cd70b2703877b96afa8815797c6d8e851`): Built on Windows x64; `--lib` passed **`1047 passed, 0 failed, 28 ignored`** plus integration targets (`owner_gate`, `logs`, `storage_consent`, `modpack_headline`, `desktop`).
- **Windows Engine Runtime & Single-Player / Offline Multiplayer (Run `49114798044`):**
  - **Single-Player (`--offscreen`, `SmokeWorld`):** Consumed live Mojang `26.3` bootstrapped resources (`35723 block states, 1658 items, 67 biomes`), initialized DX12 software renderer (`Microsoft Basic Render Driver`), generated `49` chunks, meshed `355` sections, rendered `19` frames in `28.95 s`, spawned player `[167.5, 75.0, 164.5]`, wrote `saves/SmokeWorld/level.dat`, and exited with `"error": null`.
  - **Offline Multiplayer TCP Handshake (`127.0.0.1:25575`):** `kurizon-client.exe --dedicated --nogui` started in offline mode; `ChroloMP` connected and reached server login dispatch (`Disconnecting ChroloMP (/127.0.0.1:62526): You are not white-listed on this server!`). Adding `white-list=false` in commit `ded3455` prepares full spawn-in validation once CI minutes reset.

## Remaining Environment / External Blockers

1. **GitHub Actions Private-Repo Spending Limit:** Downstream jobs (`Windows Runtime Engine` with `white-list=false` and `Package`) in Run `49121666459` did not start due to `The job was not started because recent account payments have failed or your spending limit needs to be increased`.
2. **Physical Windows 10/11 GPU Desktop Tests:** Interactive GPUI window rendering (`kurizon-launcher.exe`), interactive D3D12/Vulkan GPU gameplay (`kurizon-client.exe`), live Microsoft OAuth browser device-code sign-in (`RUSTXCRAFT_MSA_CLIENT_ID`), Windows Credential Manager token roundtrip, and joining external `online-mode=true` / `online-mode=false` vanilla servers remain to be executed on a physical Windows PC.
