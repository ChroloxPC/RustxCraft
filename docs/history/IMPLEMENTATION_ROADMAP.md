# RustxCraft — Implementation Roadmap & Completion Matrix

**Project:** RustxCraft  
**Creator / Developer:** Chrolo  
**Updated:** 2026-12-13  

---

## 1. REA-Powered Reverse Engineering Findings

Real shipped Starling (`v0.9.2`) and local compiled RustxCraft binaries were inspected statically with REA (`rea` MCP):

- **`StarlingVisuals.zip`** (`sha256: a8a07217...980cac`, 18,239 bytes, REA Evidence `ev_06a3d21a...`):
  - Verified as a complete Iris/OptiFine shader pack (`shaders/block.properties`, `shaders/shaders.properties`, `shaders/gbuffers_*.vsh/.fsh`, `shaders/composite.*`, `shaders/program/*.glsl`). Matches `rustxcraft-resources::importer` `ShaderPack` classification (`shaders/`) and RustxCraft's `rustxcraft-shaders` + `launcher/src/browser.rs` shader workflow.
- **`starling-0.9.2-arm64-v8a.apk`** (`sha256: 00918539...19fa01`, 95,202,033 bytes, `io.github.juanluci.starling`, REA Evidence `ev_48bf09c9...` / `ev_9257b8c6...`):
  - `assets/prepare-kit.zip` (1,677,808 bytes, 531 entries, `ev_64541a93...`): Bundles Android Java preparation & parity oracle sources (`mods/sunrise/...`). RustxCraft cleanly replaces this on Windows using direct `rustxcraft-prepare` execution + `java_bootstrap.rs` temporary Mojang Java 25 acquisition.
  - `assets/lowbudget.zip` (898,457 bytes, 58 entries, `ev_906f5835...`): Android-specific fallback GUI texture/font pack; unnecessary on Windows where full official Mojang resources are bootstrapped.
  - `lib/arm64-v8a/libstarling_java.so` (`3c9bdd73...`, 7,496 bytes, 0 exports) and `lib/arm64-v8a/libsunrise_android.so` (`6a70e01a...`, 2,792,376 bytes, 11 JNI exports, `ev_3e53840f...`): Confirms Android W^X workaround (`libstarling_java.so`), SAF import bridge (`nativeDocumentResult`), and Starling's diagnostic ZIP exporter (`DiagnosticsActivity_makeReport`).
  - **Action converted into implementation:** Added `rustxcraft diagnostics --export-zip <PATH>` (`export_diagnostics_zip` in `crates/rustxcraft-cli`) bundling `diagnostics.json` + recent logs/crash-reports without secrets.
- **Local ELF & Windows PE Binary Audits (`target/debug/rustxcraft`, `target/debug/rustxcraft-prepare`, Run `49121666459` EXEs):**
  - ELF (`inspect_native_exports` `ev_137676c4...` / `ev_38863d03...`, `inspect_rust_binary` `ev_d8f53a70...`, `inspect_byte_entropy` `ev_001f159c...`): `0` dynamic exports, mean entropy `5.8109`.
  - Windows PE x64 (`inspect_pe_imports`, `inspect_pe_resources` on Run `49121666459` artifacts): `rustxcraft.exe` (`5,027,840` B, `7` system DLLs, `160` imports incl. `CredReadW`/`CredWriteW`/`CredDeleteW`, `ev_50c297ef...`); `rustxcraft-launcher.exe` (`85,425,664` B, `30` system DLLs, `393` imports, `10` PE resources, `ev_b3454280...` / `ev_ddeb3771...`); `rustxcraft-client.exe` (Run `49107770991`: `166,452,224` B, `26` system DLLs, `413` imports, `ev_6dd8a755...`).

---

## 2. Phase 0–7 Roadmap

- **Phase 0 — Repository & Environment Audit `[DONE]`**: Initialized from Horizon base (`01340c10`) & Starling (`f7104d9e49`), documented `LICENSE_PROVENANCE.md`, `WINDOWS_PORTING_AUDIT.md`, and toolchain constraints.
- **Phase 1 — Starling Bootstrap Research `[DONE]`**: Traced Mojang manifest, pins, downloader, Java bootstrap, `.starling` bundles, and account auth (`STARLING_BOOTSTRAP_RESEARCH.md`, `GAME_RESOURCE_PIPELINE.md`).
- **Phase 2 — `rustxcraft-resources` Crate `[DONE — Host Tested & Windows-CI Verified]`**: `pins.rs`, `planner.rs`, `downloader.rs`, `java_bootstrap.rs`, `activation.rs`, `importer.rs`, `windows_paths.rs`, plus `ensure_raw_minecraft` and `horizon-resources.json` -> `rustxcraft-resources.json` normalization.
- **Phase 3 — `rustxcraft-accounts` Crate `[DONE — Host Tested & Windows-CI Verified]`**: Microsoft device-code -> XBL -> XSTS -> Minecraft Services -> `entitlements/mcstore`, chunked Windows Credential Manager backend (`CredReadW`/`CredWriteW`/`CredDeleteW`), ChaCha20-Poly1305 encrypted fallback, and `Profile::Offline` vs `Profile::Microsoft`.
- **Phase 4 — `rustxcraft-cli`, Engine & Launcher Integration `[DONE — Local Verified / Win CI Pre-Rebrand Verified]`**: `rustxcraft` CLI (`bootstrap`, `check`, `import`, `account`, `launch`, `diagnostics --export-zip`), `engine_compat.rs` proofs, `launcher/` offline preparation & UI (`1047/1047` `--lib` + `7/7` integration pre-rebrand on `windows-latest`), complete legacy -> `RustxCraft` rename (`8,218` files, `411` paths, custom RustxCraft icon assets), plus post-rebrand local compilation & tests across `12` workspace crates (`0` failures).
- **Phase 5 — Starling Feature Parity `[DONE for Desktop-Relevant Scope]`**: `FEATURE_PARITY_MATRIX.md` complete; Android-only drivers/touch/overlay/Ely.by intentionally excluded. Diagnostic ZIP export added via `--export-zip`.
- **Phase 6 — Windows Compilation, Setup Installer & Single-Player Runtime `[PRE-REBRAND VERIFIED / POST-REBRAND PENDING CI BILLING]`**: `.github/workflows/rustxcraft-windows.yml` now stages all 4 rebranded `.exe`s + `rustxcraft-launcher-setup.exe` + `SHA256SUMS.txt` + license notices and verifies quiet setup/uninstall (`launcher/src/installer.rs`). Pre-rebrand Runs `49121666459` / `49114798044` built all 4 binaries and proved live Mojang `26.3` download, JDK 25 export, and `--offscreen` DX12 rendering; post-rebrand Run `49135504587` (`e73cc6a2`) was blocked before start by GitHub Actions billing limits.
- **Phase 7 — Offline MP Full-Session CI & Physical Windows GPU Desktop `[BLOCKED ON BILLING + PHYSICAL PC — NOT RELEASE-READY]`**: Offline MP TCP handshake proved pre-rebrand in Run `49114798044`; `white-list=false` CI finish check, clean Windows `.exe` setup/uninstall, interactive GPUI launcher/client startup, hardware GPU rendering, live Microsoft OAuth browser flow, Windows Credential Manager roundtrip, and external online/offline server play remain to be executed on resolved Windows CI / physical Windows 10/11 hardware.

---

## 3. Feature & Subsystem Classification Matrix

*(Per classification stages: **IMPLEMENTED → TESTED → WINDOWS-VERIFIED → RUNTIME-VERIFIED → RELEASE-READY**)*

| Subsystem | Current Highest Verified Stage | Local Host Status (Post-Rebrand) | Windows Status |
|---|---|---|---|
| **Branding, Assets & Icons (`RustxCraft` + Horizon notices)** | **TESTED** | `0` legacy fork-name matches; icons `.png`/`.ico`/`.icns` generated | Post-rebrand CI pending billing |
| **Resource Planner, Pins & Pooled Downloader (`rustxcraft-resources`)** | **RUNTIME-VERIFIED (pre-rebrand)** | **TESTED** (`10/10` pass, fmt/clippy clean) | **WINDOWS-VERIFIED** & **RUNTIME-VERIFIED** (Run `49121666459` / `49114798044` Mojang `26.3`) |
| **Java 25 Bootstrap & Prepare (`java_bootstrap.rs`, `rustxcraft-prepare`)** | **RUNTIME-VERIFIED (pre-rebrand)** | **TESTED** (`57/57` pass + `15` daily ignored) | **RUNTIME-VERIFIED** (`Done in 46.8 s` w/ Temurin JDK 25) |
| **Archive Importer & Normalization (`importer.rs`)** | **WINDOWS-VERIFIED (pre-rebrand)** | **TESTED** (`engine_compat` `4/4` pass) | **WINDOWS-VERIFIED**; interactive drag/drop PC test pending |
| **Microsoft OAuth + Offline Profiles (`rustxcraft-accounts`)** | **WINDOWS-VERIFIED (pre-rebrand)** | **TESTED** (`4/4` pass w/ mock auth/store) | **WINDOWS-VERIFIED** (Winsock mock + PE `Cred*` imports `ev_50c297ef`); live MSA needs Azure Client ID + PC |
| **`rustxcraft.exe` CLI & Diagnostics ZIP (`rustxcraft-cli`)** | **RUNTIME-VERIFIED (pre-rebrand)** | **TESTED** (`1 + 4` pass, fmt/clippy clean) | **RUNTIME-VERIFIED** (live bootstrap & check in CI `49121666459`) |
| **Core Engine, Protocol, Assets & Mods (`core`, `protocol`, `assets`, `mod-package`, `cargo-rustxcraft-mod`, `perf`, `shader-api`)** | **TESTED (post-rebrand) / RUNTIME-VERIFIED SP (pre-rebrand)** | **TESTED** (`1,271` unit/bin tests pass across crates post-rebrand; `client`/`game`/`server` `cargo check` pass) | Pre-rebrand SP **RUNTIME-VERIFIED** (`49` chunks, `355` meshed sections, `19` frames, `level.dat`); post-rebrand CI pending billing |
| **Multiplayer Networking (`rustxcraft-protocol`, dedicated server)** | **TESTED (post-rebrand) / HANDSHAKE-VERIFIED (pre-rebrand)** | **TESTED** (`573/573` pass post-rebrand) | Offline TCP login reached server dispatch (`49114798044`); full spawn-in (`white-list=false`) pending CI billing/PC |
| **GPUI Launcher (`launcher/`, `rustxcraft-launcher.exe`)** | **WINDOWS-VERIFIED (pre-rebrand)** | Blocked on Android (`trash` crate lacks android platform) | Pre-rebrand **WINDOWS-VERIFIED** (`1047/1047` `--lib`, `7/7` integ in `49121666459`); post-rebrand CI & GUI click-through pending |
| **Hardware GPU, Live MSA Sign-In & Online-Mode Servers** | **IMPLEMENTED** | Host lacks Windows GPU & Azure interactive session | Pending physical Windows 10/11 PC (**Not yet RUNTIME-VERIFIED or RELEASE-READY**) |
