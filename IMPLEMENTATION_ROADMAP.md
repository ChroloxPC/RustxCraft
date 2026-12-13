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
- **Local ELF & Windows PE Binary Audits (`target/debug/rustxcraft`, `target/debug/kurizon-prepare`, Run `49121666459` EXEs):**
  - ELF (`inspect_native_exports` `ev_137676c4...` / `ev_38863d03...`, `inspect_rust_binary` `ev_d8f53a70...`, `inspect_byte_entropy` `ev_001f159c...`): `0` dynamic exports, mean entropy `5.8109`.
  - Windows PE x64 (`inspect_pe_imports`, `inspect_pe_resources` on Run `49121666459` artifacts): `rustxcraft.exe` (`5,027,840` B, `7` system DLLs, `160` imports incl. `CredReadW`/`CredWriteW`/`CredDeleteW`, `ev_50c297ef...`); `kurizon-launcher.exe` (`85,425,664` B, `30` system DLLs, `393` imports, `10` PE resources, `ev_b3454280...` / `ev_ddeb3771...`); `kurizon-client.exe` (Run `49107770991`: `166,452,224` B, `26` system DLLs, `413` imports, `ev_6dd8a755...`).

---

## 2. Phase 0–7 Roadmap

- **Phase 0 — Repository & Environment Audit `[DONE]`**: Cloned Kurizon (`01340c10`) & Starling (`f7104d9e49`), documented `LICENSE_PROVENANCE.md`, `WINDOWS_PORTING_AUDIT.md`, and toolchain constraints.
- **Phase 1 — Starling Bootstrap Research `[DONE]`**: Traced Mojang manifest, pins, downloader, Java bootstrap, `.starling` bundles, and account auth (`STARLING_BOOTSTRAP_RESEARCH.md`, `GAME_RESOURCE_PIPELINE.md`).
- **Phase 2 — `rustxcraft-resources` Crate `[DONE — Host Tested & Windows-CI Verified]`**: `pins.rs`, `planner.rs`, `downloader.rs`, `java_bootstrap.rs`, `activation.rs`, `importer.rs`, `windows_paths.rs`, plus `ensure_raw_minecraft` and `horizon-resources.json` -> `kurizon-resources.json` normalization.
- **Phase 3 — `rustxcraft-accounts` Crate `[DONE — Host Tested & Windows-CI Verified]`**: Microsoft device-code -> XBL -> XSTS -> Minecraft Services -> `entitlements/mcstore`, chunked Windows Credential Manager backend (`CredReadW`/`CredWriteW`/`CredDeleteW`), ChaCha20-Poly1305 encrypted fallback, and `Profile::Offline` vs `Profile::Microsoft`.
- **Phase 4 — `rustxcraft-cli`, Engine & Launcher Integration `[DONE — Windows CI Verified]`**: `rustxcraft` CLI (`bootstrap`, `check`, `import`, `account`, `launch`, `diagnostics --export-zip`), `engine_compat.rs` integration proofs, `launcher/` (`1047 passed` `--lib` + integration targets on `windows-latest`), and repaired upstream mod-package fixture corruption.
- **Phase 5 — Starling Feature Parity `[DONE for Desktop-Relevant Scope]`**: `FEATURE_PARITY_MATRIX.md` complete; Android-only drivers/touch/overlay/Ely.by intentionally excluded. Diagnostic ZIP export added via `--export-zip`.
- **Phase 6 — Windows Compilation & Single-Player Runtime `[DONE — Artifacts Built & SP Runtime Verified]`**: Run `49121666459` compiled/verified all 4 `.exe`s (`rustxcraft.exe`, `kurizon-prepare.exe`, `kurizon-client.exe`, `kurizon-launcher.exe`); Run `49114798044` verified live Mojang `26.3` download, JDK 25 export, `--offscreen` DX12 rendering, chunk generation (`49`), meshing (`355` sections), `19` world frames, and `saves/SmokeWorld/level.dat`.
- **Phase 7 — Offline MP Full-Session CI & Physical Windows GPU Desktop `[PARTIAL — Awaiting CI Billing/Minutes + Physical PC]`**: TCP offline-mode login handshake verified in Run `49114798044` (`Disconnecting ChroloMP: You are not white-listed on this server!`); `white-list=false` fix (`ded3455`) could not run in Run `49121666459` due to GitHub Actions private-repo spending limit. Interactive GPU launcher/client, live Microsoft OAuth browser flow, and external `online-mode=true` server play require a physical Windows 10/11 PC.

---

## 3. Transparent Completion Matrix

| Component | Implemented | Host Unit/Integ Tested | Windows CI Compiled/Tested | Windows Runtime Verified |
|---|---|---|---|---|
| **Resource Planner, Pins & Pooled SHA-1 Downloader (`rustxcraft-resources`)** | Yes | Yes (`10 passed`) | Yes (Run `49121666459`) | Yes (live Mojang `26.3` in Runs `49114798044` & `49121666459`) |
| **Java 25 Discovery & Temp Runtime Cleanup (`java_bootstrap.rs`)** | Yes | Yes | Yes | Yes (`Temurin JDK 25`, `46.8 s` in `49121666459`) |
| **`.starling` Normalization & Archive Importer (`importer.rs`)** | Yes | Yes (+ `engine_compat`) | Yes | Pending PC GUI drag/drop |
| **Microsoft Auth + Entitlements + Offline Profiles (`rustxcraft-accounts`)** | Yes | Yes (`4 passed`) | Yes (Winsock mock passed) | Live MSA requires Azure Client ID + PC browser |
| **Windows Credential Manager Backend (`CredReadW`/`CredWriteW`)** | Yes (`#[cfg(windows)]`) | N/A (Windows-only) | Yes (PE imports verified via REA) | Needs live Windows desktop session |
| **`rustxcraft.exe` CLI + Diagnostic ZIP + Engine Integration** | Yes | Yes (`1 + 4 tests` + `kurizon-mod-package` `229 passed`) | Yes (Run `49121666459`) | Yes (CLI + `--resources` launch) |
| **`kurizon-prepare.exe` (`kurizon-prepare`)** | Preserved + Wired | Yes (`59 passed`, `16 ignored`) | Yes (Run `49121666459`) | Yes (exported `26.3` resources for engine) |
| **`kurizon-client.exe` (`kurizon-game`)** | Preserved | Blocked (`libudev` missing on Android) | Yes (`build-client` `49121666459`) | Yes SP `--offscreen` (`49114798044`: `49` chunks, `19` frames); Offline MP TCP handshake verified; full MP & GPU GUI pending PC/CI minutes |
| **`kurizon-launcher.exe` (GPUI + Offline Profiles + Branding)** | Yes | Not runnable on Android | Yes (`1047/1047` `--lib` + `7/7` integration in `49121666459`) | Pending physical Windows GPU PC |
