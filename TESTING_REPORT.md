# RustxCraft — Testing Report

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**Date:** 2026-12-13  
**Test Host:** `aarch64-linux-android` (`rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0`)

---

## 1. Executed Checks & Observed Results

### 1.1 Formatting (`rustfmt`)
- **Command:** `cargo fmt -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli -- --check`
- **Result:** **PASS** (exit code `0`).

### 1.2 Unit & Integration Tests (`cargo test`)
- **Command:** `cargo test -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli -p kurizon-prepare`
- **Results (exit code `0`):**
  - `rustxcraft-resources`: **10 passed, 0 failed, 0 ignored**
    - `pins::tests::parses_research_lock_and_rejects_traversal`
    - `pins::tests::parses_version_manifest_v2`
    - `planner::tests::builds_windows_plan_with_client_server_natives_and_deduped_assets`
    - `planner::tests::rejects_mismatched_pinned_sha1`
    - `downloader::tests::downloads_with_retry_skips_valid_cache_and_verifies_sha1` (local `TcpListener` HTTP mock verifying 503 retry, valid-SHA-1 cache skip, and SHA-1 check)
    - `java_bootstrap::tests::recognizes_windows_platforms`
    - `activation::tests::activates_atomically_and_recovers_interrupted_swap`
    - `activation::tests::recovers_leftover_backup_when_destination_is_absent`
    - `importer::tests::classifies_and_installs_starling_and_pack_archives`
    - `windows_paths::tests::constructs_consistent_roots`
  - `rustxcraft-accounts`: **4 passed, 0 failed, 0 ignored**
    - `store::tests::chunked_credential_store_splits_updates_and_cleans_tail`
    - `store::tests::encrypted_file_store_seals_and_roundtrips`
    - `auth::tests::verifies_minecraft_ownership_and_rejects_non_owners` (local `TcpListener` mock verifying XBL -> XSTS -> Minecraft login -> `entitlements/mcstore` enforcement)
    - `profiles::tests::manages_offline_and_microsoft_profiles_without_leaking_tokens`
  - `rustxcraft-cli`:
    - Unit test (`src/lib.rs`): **1 passed, 0 failed, 0 ignored** (`builds_offline_multiplayer_launch_command_without_developer_single_player_lock`)
    - Integration tests (`tests/engine_compat.rs`): **4 passed, 0 failed, 0 ignored**
      - `prepared_resources_are_consumed_by_kurizon_core_and_assets_engine`
      - `imported_starling_resource_bundle_normalizes_for_kurizon_engine`
      - `offline_profile_handoff_matches_kurizon_protocol_offline_uuid_and_login_contract`
      - `missing_resources_invalid_archives_and_failed_staging_preserve_installation`
  - `kurizon-prepare`: **59 passed, 0 failed, 16 ignored (`daily`)** (57 lib tests + 2 binary tests + 1 ignored integration test `java_selection`)

### 1.3 Static Analysis (`clippy`)
- **Command:** `cargo clippy --no-deps -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli --all-targets -- -D warnings -A dead_code`
- **Result:** **PASS** (exit code `0`; zero warnings in `rustxcraft-resources`, `rustxcraft-accounts`, `rustxcraft-cli`).
- *Note:* Upstream `crates/kurizon-guest-stack/src/lib.rs:311` emits an unused-constant `dead_code` warning on this `aarch64-linux-android` host target, which `-A dead_code` accommodates when checking path dependencies.

### 1.4 End-to-End CLI Smoke Run (`rustxcraft` binary in isolated `RUSTXCRAFT_HOME`/`RUSTXCRAFT_CACHE`)
- `rustxcraft check` on empty home -> `rc=1` (`MISSING: ... is not prepared`)
- `rustxcraft import <complete.starling>` -> `rc=0` (normalized `horizon-resources.json` / `horizon-prepare.json` → `kurizon-resources.json` / `kurizon-prepare.json`)
- `rustxcraft check` after import -> `rc=0` (`OK: ... is complete and current for Minecraft 26.3`)
- `rustxcraft import <corrupt.starling>` -> `rc=1` (`Unrecognized archive or file format`)
- `rustxcraft account add-offline ChroloSmoke` / `add-offline AltUser` / `select offline:ChroloSmoke` / `list` / `remove offline:AltUser` -> all `rc=0`
- `rustxcraft launch ... --server 127.0.0.1:25565 --dry-run` -> `rc=0` (`--resources ... --game-dir ... --name ChroloSmoke --server 127.0.0.1:25565`)
- `rustxcraft diagnostics` -> `rc=0` (`"resources_ready": true`, `"resource_gaps": []`, `"creator": "chrolo"`)

---

## 2. Checks Not Executed or Blocked on This Host (Environment Constraints)

- `cargo check -p kurizon-client --lib` on `aarch64-linux-android` **FAILED** in `hidapi-2.6.7/build.rs` (`Unable to find libudev` via `pkg-config`). (`kurizon-core`, `kurizon-assets`, `kurizon-world`, `kurizon-protocol`, `kurizon-platform`, and `kurizon-prepare` build and pass on host.)
- `x86_64-pc-windows-msvc` / `x86_64-pc-windows-gnu` target compilation and `launcher/` GPUI build/tests (`launcher/Cargo.toml` requires desktop Wayland/X11 or Windows SDK + MSVC + `x86_64-pc-windows-msvc` target stdlib).
- Live Windows runtime testing, JDK 25 Mojang export, live Microsoft device-code auth, and live multiplayer server connections (automated Windows build/test CI is defined in `.github/workflows/rustxcraft-windows.yml`).
