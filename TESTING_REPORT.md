# RustxCraft — Testing Report

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**Date:** 2026-12-13  

---

## 1. Local Linux/Android Host Verification (`aarch64-linux-android`, `rustc 1.100.1`)

### 1.1 Formatting (`rustfmt`)
- **Command:** `cargo fmt --check -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli -p kurizon-prepare`
- **Result:** **PASS** (`exit 0`).

### 1.2 Unit & Integration Tests (`cargo test`)
- **Command:** `cargo test -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli -p kurizon-prepare` (`exit 0`):
  - `rustxcraft-resources`: **10 passed, 0 failed, 0 ignored**
  - `rustxcraft-accounts`: **4 passed, 0 failed, 0 ignored**
  - `rustxcraft-cli`: **1 lib passed + 4 `engine_compat` integration tests passed** (`0 failed`, including diagnostics ZIP export & Mojang/Starling/Kurizon engine format verification)
  - `kurizon-prepare`: **57 lib + 2 bin tests passed (`59 passed, 0 failed`), 16 ignored (`daily`)**
- **Command:** `cargo test -p kurizon-mod-package --features index --lib` (`exit 0`):
  - **229 passed, 0 failed, 2 ignored** (verifying repaired binary fixtures `coords_hud-0.1.0.hmod`, `cozy-1.0.0.hpack`, `glow-1.0.0.hshader`, `test.pub`, and `coords_hud-0.1.0.hmod.minisig` with `minisign-verify`).

---

## 2. Windows x64 CI Verification (`windows-latest`, GitHub Actions `ChroloxPC/RustxCraft`)

### 2.1 Run `49121666459` (commit `ded3455`) — Builds, Unit/Integration Suites & Live Bootstrap
- **`Checks & Live Mojang Bootstrap (Windows x64)` (Job `151104156262` — PASS in `8m9s`):**
  - `cargo fmt --check`, `cargo clippy --no-deps ... -- -D warnings -A dead_code` on RustxCraft crates: **PASS**.
  - Windows `cargo test` (`rustxcraft-resources` 10, `rustxcraft-accounts` 4, `rustxcraft-cli` 1 + 4, `kurizon-prepare` 56 + 2 + 1/ignored + 1 ignored `java_selection`, `0` failed): **PASS**.
  - Live Mojang `26.3` download + Temurin JDK 25 `kurizon-prepare.exe` export (`Done in 46.8 s`) + `rustxcraft.exe check` (`OK: ... is complete and current for Minecraft 26.3`): **PASS**.
  - Built `rustxcraft.exe` (`5,027,840` B, SHA-256 `1eba402a...372fc`) & `kurizon-prepare.exe` (`2,313,728` B, SHA-256 `e54e54b7...70464`).
- **`Build kurizon-client.exe (Windows x64)` (Job `151104156238` — PASS in `51m13s`):**
  - Built `kurizon-client.exe` (`166,452,224` B, SHA-256 `83789abd...1bee98`); passed `check_pe_arch.py x64` and `check_imports.py`.
- **`Build & Test kurizon-launcher.exe (Windows x64)` (Job `151104155989` — PASS in `55m52s`):**
  - Built `kurizon-launcher.exe` (`85,425,664` B, SHA-256 `7f8ab45c...6d8e851`); passed `check_pe_arch.py x64`, `check_imports.py`, and `--version`.
  - `cargo test --release --manifest-path launcher/Cargo.toml --lib -- --test-threads=2`: **1047 passed, 0 failed, 28 ignored** (up from `1021 passed, 26 failed` in Run `49100737096`).
  - `cargo test --release --manifest-path launcher/Cargo.toml --test owner_gate --test logs --test storage_consent --test modpack_headline --test desktop -- --test-threads=2`: **7 passed (`1+2+3+1`), 0 failed**.
- **Downstream Jobs (`Windows Runtime Engine` `151121073810` & `Package` `151122673896`):**
  - **BLOCKED BEFORE START:** GitHub Actions private-repo billing/spending limit reached (`The job was not started because recent account payments have failed or your spending limit needs to be increased`).

### 2.2 Run `49114798044` (commit `2d9bca7`) — Windows Engine Offscreen Single-Player & Dedicated Server Validation
- **Single-Player (`kurizon-client.exe --offscreen --world SmokeWorld --seed 1 --render-distance 2 --world-frames 15`):** **PASS** (`sp-smoke.json`):
  - Bootstrapped Mojang `26.3` with JDK 25 (`Done in 67.1 s`, `Sound assets ready: 4962 files, 377.3 MB`).
  - Engine loaded `35723 block states, 1658 items, 67 biomes`, initialized DirectX 12 (`Microsoft Basic Render Driver`), generated `49` chunks, meshed `355` sections, rendered `19` frames in `28.95 s`, spawned player `[167.5, 75.0, 164.5]`, saved `saves/SmokeWorld/level.dat`, exited with `"error": null`.
- **Offline Multiplayer (`--dedicated --nogui --port 25575` + `--offscreen --name ChroloMP --server 127.0.0.1:25575`):** **PARTIAL / HANDSHAKE VERIFIED**:
  - Dedicated server started in offline mode (`**** SERVER IS RUNNING IN OFFLINE/INSECURE MODE!`, `Done (5.320s)!`) and accepted client connection on `127.0.0.1:25575` (`Disconnecting ChroloMP (/127.0.0.1:62526): You are not white-listed on this server!`).
  - Commit `ded3455` added `white-list=false` to `server.properties`, awaiting GitHub Actions billing/minute renewal or local Windows run to verify full `mp-smoke.json` chunk/frame completion.

---

## 3. REA Static PE Verification (Windows x64 Artifacts from Run `49121666459`)

- `rustxcraft.exe`: `inspect_pe_imports` (`ev_50c297ef06e1c7176fbfda8317cca45f95536dd40083ce3d1f49903d0bef8754`) -> PE32+ x86_64, `7` Windows system DLLs only (`160` imports, zero non-system/VCRuntime DLLs), `advapi32.dll` (`CredReadW`, `CredWriteW`, `CredDeleteW`, `CredFree`).
- `kurizon-launcher.exe`: `inspect_pe_imports` (`ev_b3454280b6c425dc28b8e51fc3dce33ec8f89429cc3a2789261d74377a6769f4`) -> `30` Windows system DLLs (`393` imports, zero MSVC CRT DLLs); `inspect_pe_resources` (`ev_ddeb37717be94e3ad1936177183878079e554e13136a1c18da94cda8d18de5d6`) -> `10` PE resources (`RT_GROUP_ICON`, `RT_VERSION`, `RT_MANIFEST`).
- `kurizon-client.exe` (Run `49107770991`): `inspect_pe_imports` (`ev_6dd8a755...`) -> `26` system DLLs (`413` imports); `inspect_pe_resources` (`ev_d7a1213b...`) -> `9` PE resources (`RT_GROUP_ICON`, `RT_VERSION`).

---

## 4. Not Yet Verified (Requires Physical Windows GPU Desktop / CI Minutes)

- Full `mp-smoke.json` completion after `white-list=false` (`ded3455`, blocked by GitHub Actions billing limit).
- Interactive GPUI window rendering (`kurizon-launcher.exe`) and interactive hardware GPU gameplay (`kurizon-client.exe`).
- Live Microsoft device-code authentication (`RUSTXCRAFT_MSA_CLIENT_ID`), Windows Credential Manager token persistence, and connecting to an external `online-mode=true` server.
