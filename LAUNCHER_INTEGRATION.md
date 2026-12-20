# Launcher Integration Guide

**Project:** RustxCraft  
**Creator:** chrolo

---

## Backend & CLI Entrypoints

- **Core Library:** `crates/rustxcraft-resources` exposes `ManifestCache`, `VersionMetadata`, `install_version`, `inspect_version_disk`, `scan_local_versions`, `build_catalog`, `classify_engine_compatibility`, and `detect_available_javas`.
- **Unified CLI (`crates/rustxcraft-cli`):**
  - `rustxcraft versions [--snapshots] [--old] [--search QUERY] [--refresh] [--json]` — Lists live/cached Mojang versions with install status (`Available`, `Installed`, `Incomplete`, `Failed`).
  - `rustxcraft install <VERSION> [--concurrency N] [--force] [--refresh] [--no-java] [--include-server] [--json]` — Installs any Mojang version (`latest`, `latest-snapshot`, `26.4.1`, `1.21.4`, `1.12.2`, etc.) with SHA-1 verification, native extraction, and compatibility reporting.
  - `rustxcraft status [<VERSION>] [--json]` — Reports on-disk verification and separates Java Edition support from native engine compatibility.
  - `rustxcraft bootstrap` / `check` / `diagnostics` — Prepares native engine resources (`research-lock.json`) and reports detected Java runtimes + local versions.

## Launcher Integration (`launcher/src/`)

- **Version Discovery (`launcher/src/minecraft_versions.rs`):** `Versions::parse` rejects empty/zero-version payloads; `load_outcome()` preserves `from_cache` and `refresh_error`; cache updates use atomic `.part` + rename writes.
- **Release Feed Diagnostics (`launcher/src/backend.rs`):** `release_list()` and `releases_from_network()` fall back to `FALLBACK_REPO` (`ChroloxPC/RustxCraft`) when upstream `REPO` returns HTTP 404, and return an explicit error instead of silently returning an empty list.
- **Verified Game Downloads (`launcher/src/mojang.rs` & `backend.rs`):** `mojang::download_http_verified` returns `DownloadReport { assets_complete, asset_error }`, rejects 0-byte downloads, and `backend::java_game` verifies `version_files_intact` (`<id>.json`, non-empty `<id>.jar`, and `assetIndex` file) before skipping downloads or writing `.downloaded`.
- **Java Selection & Launch (`launcher/src/java.rs` & `java_launch.rs`):** Reads `javaVersion` from version metadata dynamically, rejects architecture-mismatched `OS_ARCH` homes, cleans stale natives before unpacking, and supports both modern `arguments` and legacy `minecraftArguments` + `virtual`/`map_to_resources` assets.
- **UI States (`launcher/src/new_instance.rs`, `glass_instance_java.rs`, `blocks_versions.rs`):** Exposes loading, filtered empty, success, and actionable error states with `Retry` actions so failed network fetches never silently look like empty catalogs.
- **Authentication Separation:** Mojang manifest/version metadata discovery (`minecraft_versions`, `ManifestCache`) requires no Microsoft sign-in; `rustxcraft-accounts` / `account.rs` handles Microsoft OAuth + Xbox Live + XSTS + `entitlements/mcstore` separately for licensed Java Edition play and keeps tokens out of logs and CLI arguments.
