# RustxCraft — Testing Report

**Project:** RustxCraft  
**Creator / Developer:** Chrolo  
**Date:** 2026-12-13  

---

## 1. Post-Rebrand Local Host Verification (`aarch64-linux-android`, `rustc 1.100.1`)

All checks below ran **after** the complete branding & crate migration (verified `0` remaining legacy fork-name matches via case-insensitive search):

### 1.1 Formatting & Clippy
- `cargo fmt --check -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli -p rustxcraft-prepare`: **PASS** (`exit 0`).
- `cargo clippy --no-deps -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli --all-targets -- -D warnings -A dead_code`: **PASS** (`exit 0`; zero warnings in `rustxcraft-*` crates; `-A dead_code` accommodates `rustxcraft-guest-stack/src/lib.rs:311` on `aarch64`).

### 1.2 Library & Integration Checks (`cargo check` & `cargo test`)
- `cargo check -p rustxcraft-client --lib --no-default-features`: **PASS** (`exit 0`; note `--no-default-features` excludes `controllers`/`hidapi` which requires `libudev` absent on Android).
- `cargo check -p rustxcraft-game -p rustxcraft-server -p cargo-rustxcraft-mod -p rustxcraft-perf -p rustxcraft-perf-format --no-default-features`: **PASS** (`exit 0`).
- `cargo test` exact counts (all **`0` failed**):
  - `rustxcraft-resources` (`--lib`): **10 passed, 0 failed, 0 ignored**
  - `rustxcraft-accounts` (`--lib`): **4 passed, 0 failed, 0 ignored**
  - `rustxcraft-cli` (`--lib` + `--test engine_compat`): **1 lib + 4 integration passed, 0 failed**
  - `rustxcraft-prepare` (`--lib`): **57 passed, 0 failed, 15 ignored (`daily`)**
  - `rustxcraft-perf-format` (`--lib`): **4 passed, 0 failed, 0 ignored**
  - `rustxcraft-perf` (`--lib`): **25 passed, 0 failed, 0 ignored**
  - `rustxcraft-protocol` (`--lib`): **573 passed, 0 failed, 19 ignored** (fixed `[24, 17]` wire length, MD5-v3 UUID, and upstream Horizon hex/assertion mismatches)
  - `rustxcraft-mod-package` (`--features index --lib`): **229 passed, 0 failed, 2 ignored** (verifying repaired & re-signed `.hmod`/`.hpack`/`.hshader`/`.minisig` fixtures)
  - `rustxcraft-core` (`--lib`): **253 passed, 0 failed, 10 ignored**
  - `cargo-rustxcraft-mod` (`--bins`): **64 passed, 0 failed, 2 ignored**
  - `rustxcraft-assets` (`--lib`): **121 passed, 0 failed, 0 ignored**
  - `rustxcraft-shader-api` (`--lib`): **2 passed, 0 failed, 0 ignored**

---

## 2. Historical Windows CI & Runtime Evidence (Pre-Rebrand Commits `2d9bca7` & `ded3455`)

*Note: These Windows CI runs executed cleanly on `windows-latest` prior to the full `RustxCraft` package/binary rename. Post-rebrand Windows CI re-validation is pending external resolution of GitHub Actions private-repo billing limits.*

### 2.1 GitHub Actions Run `49121666459` (commit `ded3455`)
- **`Checks & Live Mojang Bootstrap (Windows x64)` (PASS, `8m9s`):** Live Mojang `26.3` download + Temurin JDK 25 preparation (`Done in 46.8 s`), Windows tests passed (`0` failures), built CLI (`5,027,840` B, PE imports verified via REA `ev_50c297ef...` including `advapi32.dll` `CredReadW`/`CredWriteW`/`CredDeleteW`).
- **`Build` Client (PASS, `51m13s`):** Built Windows x64 client (`166,452,224` B); `check_pe_arch.py x64` & `check_imports.py` passed.
- **`Build & Test` Launcher (PASS, `55m52s`):** Built Windows x64 launcher (`85,425,664` B, PE imports `ev_b3454280...`, resources `ev_ddeb3771...`); `--lib` passed **1047 passed, 0 failed, 28 ignored**, integration targets passed **7 passed, 0 failed**.
- **`Windows Runtime Engine` & `Package`:** **Not started (billing limit reached)** — not classified as test failures.

### 2.2 GitHub Actions Run `49114798044` (commit `2d9bca7`)
- **Single-Player (`--offscreen`, `SmokeWorld`, `--seed 1 --render-distance 2 --world-frames 15`):** **PASS** (`sp-smoke.json`: `chunks: 49`, `generated: 49`, `meshed_sections: 355`, `frames: 19`, `elapsed_seconds: 28.95`, `player: [167.5, 75.0, 164.5]`, `error: null`, `saves/SmokeWorld/level.dat` saved, DX12 `Microsoft Basic Render Driver`).
- **Offline Multiplayer TCP (`--dedicated --nogui` + `--offscreen --server 127.0.0.1:25575`):** Dedicated server booted in offline mode (`Done (5.320s)!`) and accepted client login attempt (`Disconnecting ChroloMP (/127.0.0.1:62526): You are not white-listed on this server!`). `white-list=false` was added in commit `ded3455` and awaits runner availability.

---

## 3. Post-Rebrand Windows CI Status (Run `49135504587`, commit `e73cc6a2`)

- **Status:** **BLOCKED BEFORE EXECUTION** (`steps: []`, `1s`–`2s` duration; `The job was not started because recent account payments have failed or your spending limit needs to be increased`). Not counted as passed or test failure.
- Updated `.github/workflows/rustxcraft-windows.yml` to add per-user Windows `rustxcraft-launcher-setup.exe` quiet install/uninstall verification (`setup --quiet --dir` + `uninstall --quiet`) and unified bundle `SHA256SUMS.txt` + license notices (`LICENSE_PROVENANCE.md`, `DXC-NOTICE.txt`, `HORIZON_MIXINS_LICENSE`), ready once Windows CI minutes or a physical Windows MSVC host is available.

---

## 4. Not Yet Verified Post-Rebrand / Hardware-Blocked

- Post-rebrand `windows-latest` MSVC builds & Windows test suites (`rustxcraft-client.exe`, `rustxcraft-launcher.exe`, `rustxcraft-prepare.exe`, `rustxcraft.exe`, `rustxcraft-launcher-setup.exe`), quiet setup/uninstall smoke, and `white-list=false` offline MP `mp-smoke.json` completion.
- Interactive physical Windows PC launcher startup, first-run bootstrap UI, hardware GPU rendering/gameplay, live Microsoft device-code auth (`RUSTXCRAFT_MSA_CLIENT_ID`), Credential Manager live roundtrip, and external `online-mode=true` / `online-mode=false` server join (not release-ready until completed).
