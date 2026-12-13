# RustxCraft — Implementation Roadmap & Completion Matrix

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**Updated:** 2026-12-13  

---

## 1. REA-Powered Reverse Engineering Findings

Real shipped Starling (`v0.9.2`) and local compiled RustxCraft binaries were inspected statically with REA (`rea` MCP):

- **`StarlingVisuals.zip`** (`sha256: a8a07217...980cac`, 18,239 bytes, REA Evidence `ev_06a3d21a...`):
  - Verified as a complete Iris/OptiFine shader pack (`shaders/block.properties`, `shaders/shaders.properties`, `shaders/gbuffers_*.vsh/.fsh`, `shaders/composite.*`, `shaders/program/*.glsl`). Matches `rustxcraft-resources::importer` `ShaderPack` classification (`shaders/`) and Kurizon's `kurizon-shaders` + `launcher/src/browser.rs` shader workflow.
- **`starling-0.9.2-arm64-v8a.apk`** (`sha256: 00918539...19fa01`, 95,202,033 bytes, `io.github.juanluci.starling`, REA Evidence `ev_48bf09c9...` / `ev_9257b8c6...`):
  - `assets/prepare-kit.zip` (1,677,808 bytes, 531 entries, `ev_64541a93...`): Bundles Android Java preparation & parity oracle sources (`mods/sunrise/...`). RustxCraft cleanly replaces this on Windows using direct `kurizon-prepare` execution + `java_bootstrap.rs` temporary Mojang Java 25 acquisition.
  - `assets/lowbudget.zip` (898,457 bytes, 58 entries, `ev_906f5835...`): Android-specific fallback GUI texture/font pack; unnecessary on Windows where full official Mojang resources are bootstrapped.
  - `lib/arm64-v8a/libstarling_java.so` (`3c9bdd73...`, 7,496 bytes, 0 exports) and `lib/arm64-v8a/libsunrise_android.so` (`6a70e01a...`, 2,792,376 bytes, 11 JNI exports, `ev_3e53840f...`): Confirms Android W^X workaround (`libstarling_java.so`), SAF import bridge (`nativeDocumentResult`), and Starling's diagnostic ZIP exporter (`DiagnosticsActivity_makeReport`).
  - **Action converted into implementation:** Added `rustxcraft diagnostics --export-zip <PATH>` (`export_diagnostics_zip` in `crates/rustxcraft-cli`) bundling `diagnostics.json` + recent logs/crash-reports without secrets.
- **Local ELF Binary Audits (`target/debug/rustxcraft`, `target/debug/kurizon-prepare`):**
  - `inspect_native_exports` (`ev_137676c4...`, `ev_38863d03...`): Both executables expose **0 dynamic exports**.
  - `inspect_rust_binary` (`ev_d8f53a70...`) & `inspect_byte_entropy` (`ev_001f159c...`): Mean entropy `5.8109` (`69,209,696` bytes debug ELF), no unexpected encrypted payload sections. *(Full Windows PE checks — `inspect_pe_imports`, `inspect_pe_resources`, `inspect_pe_load_config` — run against Windows CI artifacts once `package-windows-x64` finishes.)*

---

## 2. Phase 0–7 Roadmap

- **Phase 0 — Repository & Environment Audit `[DONE]`**: Cloned Kurizon (`01340c10`) & Starling (`f7104d9e49`), documented `LICENSE_PROVENANCE.md`, `WINDOWS_PORTING_AUDIT.md`, and toolchain constraints.
- **Phase 1 — Starling Bootstrap Research `[DONE]`**: Traced Mojang manifest, pins, downloader, Java bootstrap, `.starling` bundles, and account auth (`STARLING_BOOTSTRAP_RESEARCH.md`, `GAME_RESOURCE_PIPELINE.md`).
- **Phase 2 — `rustxcraft-resources` Crate `[DONE — Host Tested & Windows-CI Verified]`**: `pins.rs`, `planner.rs`, `downloader.rs`, `java_bootstrap.rs`, `activation.rs`, `importer.rs`, `windows_paths.rs`, plus `ensure_raw_minecraft` and `horizon-resources.json` -> `kurizon-resources.json` normalization.
- **Phase 3 — `rustxcraft-accounts` Crate `[DONE — Host Tested & Windows-CI Verified]`**: Microsoft device-code -> XBL -> XSTS -> Minecraft Services -> `entitlements/mcstore`, chunked Windows Credential Manager backend (`CredReadW`/`CredWriteW`/`CredDeleteW`), ChaCha20-Poly1305 encrypted fallback, and `Profile::Offline` vs `Profile::Microsoft`.
- **Phase 4 — `rustxcraft-cli`, Engine & Launcher Integration `[DONE Locally — Windows Launcher & Client CI In Flight]`**: `rustxcraft` CLI (`bootstrap`, `check`, `import`, `account`, `launch`, `diagnostics --export-zip`), `engine_compat.rs` integration proofs against `kurizon-core`, `kurizon-assets`, `kurizon-protocol`, `kurizon-prepare`, plus `launcher/` offline preparation, account switching, owner gate `"Play offline"`, and RustxCraft branding.
- **Phase 5 — Starling Feature Parity `[DONE for Desktop-Relevant Scope]`**: `FEATURE_PARITY_MATRIX.md` complete; Android-only drivers/touch/overlay/Ely.by intentionally excluded. Diagnostic ZIP export added via `--export-zip`.
- **Phase 6 — Windows Compilation & Packaging `[IN PROGRESS via GitHub Actions]`**: Parallelized `.github/workflows/rustxcraft-windows.yml` building `rustxcraft.exe`, `kurizon-prepare.exe`, `kurizon-client.exe`, `kurizon-launcher.exe`, plus live Mojang bootstrap + JDK 25 prepare test in CI.
- **Phase 7 — Windows Runtime & Live Gameplay Validation `[BLOCKED ON PHYSICAL/GUI WINDOWS PC]`**: Interactive single-player world render, live Microsoft browser device-code auth, and live `online-mode=true` / `online-mode=false` vanilla multiplayer require executing the uploaded `rustxcraft-windows-x64` binaries on a Windows 10/11 desktop with GPU and network server access.

---

## 3. Transparent Completion Matrix

| Component | Implemented | Host Unit/Integ Tested | Windows CI Compiled/Tested | Windows Runtime Verified |
|---|---|---|---|---|
| **Resource Planner, Pins & Pooled SHA-1 Downloader (`rustxcraft-resources`)** | Yes | Yes (`10 passed`) | Yes (`x86_64-pc-windows-msvc`) | Pending CI live run + PC run |
| **Java 25 Discovery & Temp Runtime Cleanup (`java_bootstrap.rs`)** | Yes | Yes | Yes | Pending CI live run |
| **`.starling` Normalization & Archive Importer (`importer.rs`)** | Yes | Yes (+ `engine_compat`) | Yes | Pending PC GUI drag/drop |
| **Microsoft Auth + Entitlements + Offline Profiles (`rustxcraft-accounts`)** | Yes | Yes (`4 passed`) | Yes (Winsock mock fixed & passed) | Live MSA requires Azure Client ID + PC browser |
| **Windows Credential Manager Backend (`CredReadW`/`CredWriteW`)** | Yes (`#[cfg(windows)]`) | N/A (Windows-only) | Compiled cleanly (`cargo test` passed) | Needs live Windows desktop session |
| **`rustxcraft.exe` CLI + Diagnostic ZIP + Engine Integration** | Yes | Yes (`1 + 5 tests` + CLI smoke) | Yes | Pending PC `kurizon-client.exe` handoff |
| **`kurizon-prepare.exe` (`kurizon-prepare`)** | Preserved + Wired | Yes (`59 passed`, `16 ignored`) | Yes (`x86_64-pc-windows-msvc`) | Pending CI live JDK 25 run |
| **`kurizon-client.exe` (`kurizon-game`)** | Preserved | Blocked (`libudev` missing on Android) | **Running in `build-client` CI** | Pending Windows GPU PC |
| **`kurizon-launcher.exe` (GPUI + Offline Profiles + Branding)** | Yes | Not runnable on Android | **Running in `build-and-test-launcher` CI** | Pending Windows GPU PC |
