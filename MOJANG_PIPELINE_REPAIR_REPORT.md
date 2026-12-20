# RustxCraft Mojang Pipeline Repair Report

**Project:** RustxCraft  
**Creator:** chrolo

---

## Summary of Repairs Implemented

| Subsystem | File(s) Modified / Added | Key Fix |
| :--- | :--- | :--- |
| **Root Workspace** | `Cargo.toml` | Updated `[patch.crates-io]` and `exclude` paths to `archive/third_party/*` and `archive/tools/*`; removed moved `"xtask"` from `members` so `cargo` commands resolve cleanly. |
| **Paths & Environment** | `crates/rustxcraft-resources/src/windows_paths.rs` | Added `RUSTXCRAFT_CACHE` support alongside `RUSTXCRAFT_HOME`. |
| **Mojang Endpoints & Pins** | `crates/rustxcraft-resources/src/pins.rs` | Added `PISTON_DATA_BASE`, `LIBRARIES_BASE`, `VersionKind`, `VersionFilter`, `VersionManifest::resolve/filter/latest_release/latest_snapshot/historical_releases`, `VersionPins::from_version_json`, and `maven_relative_path`. Removed hardcoded Java 25 fallback on unpinned entries. |
| **Version Management & State** | `crates/rustxcraft-resources/src/versions.rs` | Added `ManifestCache` (TTL + atomic cache + `CacheFallback` with `refresh_error`), `VersionMetadata` (modern + legacy `minecraftArguments` + dynamic `java_requirement()`), `InstallState` (`Available`/`Installing`/`Installed`/`Incomplete`/`Failed`), `inspect_version_disk`, `scan_local_versions`, and `build_catalog`. |
| **Download Engine** | `crates/rustxcraft-resources/src/downloader.rs` | Added `fetch_metadata_checked` (rejects 0-byte, non-HTTPS, and HTML error pages), `fetch_json_verified`, streaming `.part` downloads with HTTP `206` `Range` resume, 0-byte rejection, size + SHA-1 checks, and PID/sequence-unique atomic writes. |
| **Asset & Library Planner** | `crates/rustxcraft-resources/src/planner.rs` | Added architecture-aware `library_applies` & `native_library_matches`, legacy Maven-only library URL resolution, strict asset-index hash validation, `resolve_classpath`, and Zip-Slip-safe `extract_natives`. |
| **Java Runtime Bootstrap** | `crates/rustxcraft-resources/src/java_bootstrap.rs` | Routed catalog/manifest fetches through `Downloader` with SHA-1 verification, added `"directory"` and safe `"link"` manifest handling, `detect_available_javas`, `inspect_java_home`, and temp cleanup on validation failure. |
| **Installation Coordinator & Engine Compat** | `crates/rustxcraft-resources/src/installer.rs`, `src/lib.rs` | Implemented `install_version` 12-step coordinator and `classify_engine_compatibility` separating Mojang downloadable/installable/Java-launchable support from RustxCraft's native engine target. |
| **CLI Integration** | `crates/rustxcraft-cli/src/{main.rs,lib.rs}` | Added `rustxcraft versions`, `rustxcraft install`, and `rustxcraft status`; fixed `--cleanup-java` / `--force` handling; dynamic Java diagnostics via `pins.java_major` + `detect_available_javas`. |
| **Launcher Backend & UI** | `launcher/src/{backend.rs,minecraft_versions.rs,mojang.rs,java.rs,java_launch.rs,new_instance.rs,glass_instance_java.rs}` | Stopped swallowing GitHub 404 as empty `[]` (added `FALLBACK_REPO = "ChroloxPC/RustxCraft"` + explicit 404 error), added `LoadOutcome` + atomic manifest caching, `mojang::download_http_verified`, `version_files_intact` verification before trusting `.downloaded`, `OS_ARCH` check in `java::release_version`, stale native cleanup in `java_launch::unpack_natives`, and Retry UI actions on `VersionList::Failed`. |
| **Tests** | `crates/rustxcraft-resources/tests/mojang_pipeline.rs`, `launcher/src/{minecraft_versions.rs,backend.rs}` | Added deterministic regression tests for empty/HTML/malformed responses, partial `206` resume, corruption recovery, cancellation, Zip-Slip rejection, `version_files_intact`, plus live Mojang integration test. |

---

## Before vs. After Behavior

- **Before:** `rustxcraft-resources` and `rustxcraft` CLI could only bootstrap the pinned `"26.3"` lock entry; `backend::releases()` returned `Ok([])` on 404; `java_game` trusted `.downloaded` even when assets failed; 0-byte responses without `size` could slip past checks; Java diagnostics hardcoded `25`.
- **After:** Live Mojang `version_manifest_v2.json` is dynamically queried, cached atomically, and surfaced via both `rustxcraft-resources` and `rustxcraft` CLI (`versions`, `install`, `status`); `26.4.1` and historical releases (`1.21.4`, `1.12.2`, `b1.7.3`) are dynamically discoverable, installable, and SHA-1 verified; failed/cancelled installs are recorded as `Failed`/`Incomplete` and never treated as installed; native engine compatibility is reported separately from Mojang Java Edition support.
