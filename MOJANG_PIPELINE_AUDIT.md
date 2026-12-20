# RustxCraft Mojang Pipeline Audit

**Project:** RustxCraft  
**Creator:** chrolo  
**Scope:** End-to-end audit of Mojang version discovery, resource planning, downloading, asset/library/Java resolution, launcher integration, and native engine compatibility.

---

## 1. End-to-End Data Flow Traced

```text
Mojang / GitHub Sources
  ├─ https://piston-meta.mojang.com/mc/game/version_manifest_v2.json
  ├─ https://piston-meta.mojang.com/v1/packages/<sha1>/<version>.json
  ├─ https://piston-data.mojang.com/...
  ├─ https://libraries.minecraft.net/...
  └─ https://resources.download.minecraft.net/<2-hex>/<sha1>
        │
        ▼
HTTP Clients (`ureq` in `rustxcraft-resources`, `reqwest`/`ureq` in `launcher`)
        │
        ▼
JSON Deserialization & Validation (`pins.rs`, `versions.rs`, `minecraft_versions.rs`)
        │
        ▼
Resource Planner (`planner.rs`, `mojang.rs`) ──► Bounded Downloader (`downloader.rs`, `downloads.rs`)
        │                                               │
        ▼                                               ▼
Filesystem Layout (`<data>/minecraft/{versions,libraries,assets,natives,runtime}`)
        │
        ├─► Java Edition Launch (`launcher/src/backend.rs`, `launcher/src/java_launch.rs`)
        └─► RustxCraft Native Engine Preparation (`rustxcraft-prepare` -> `<data>/resources/<version>`)
```

---

## 2. Root Causes Identified

### 2.1 Empty Release Feed in Launcher (`launcher/src/backend.rs` & `launcher/src/github.rs`)
- `backend::REPO` was set to `"rustxcraft-rust/rustxcraft"`, whose GitHub API endpoint returns **HTTP 404** while `github::MIRROR` (`https://mcp.playrustxcraft.dev/github/public`) was unreachable.
- `github::json_optional` mapped HTTP 404 to `Ok(None)`, and `backend::release_list` converted `None` into `serde_json::json!([])`, causing `backend::releases()` and `releases_from_network()` to silently return an empty `Vec<Release>` (`"No releases yet."` in `blocks_versions.rs`).

### 2.2 Static Lock Pinning in `crates/rustxcraft-resources` & `crates/rustxcraft-cli`
- `crates/rustxcraft-resources/src/pins.rs` defined `VERSION_MANIFEST_V2_URL` and `VersionManifest`, but no production code ever fetched or cached `version_manifest_v2.json`.
- `bootstrap_and_prepare` and `ensure_raw_minecraft` (`crates/rustxcraft-resources/src/lib.rs`) read `research-lock.json` exclusively (`"26.3"`), so newly released Mojang versions such as `26.4.1` or historical releases were never discoverable or installable via `rustxcraft-resources` / `rustxcraft`.
- `VersionPins::from_manifest_entry` hardcoded `java_major: 25`, and `collect_diagnostics` (`crates/rustxcraft-cli/src/lib.rs`) hardcoded `find_runtime(25, &[])`.

### 2.3 Swallowed Asset Errors & Premature `.downloaded` Markers (`launcher/src/mojang.rs` & `backend.rs`)
- `mojang::download_with` caught asset-index and asset-object errors, logged `"The sounds could not all be downloaded: {e}"`, and returned `Ok(())`.
- `backend::java_game` immediately wrote the `.downloaded` marker unconditionally and skipped verification on subsequent launches as long as `.downloaded` existed, masking incomplete or corrupted files.

### 2.4 Downloader, Planner, & Java Bootstrap Gaps
- `crates/rustxcraft-resources/src/downloader.rs`: accepted 0-byte responses when `size` was `None`, lacked `Content-Type` HTML rejection on JSON metadata fetches, lacked `Range` resume on partial downloads, and reused a non-unique `.part` name in `write_atomic`.
- `crates/rustxcraft-resources/src/planner.rs`: `library_applies` ignored `os.version` / `features` and skipped legacy Maven-only libraries lacking `downloads.artifact`; `append_asset_index` silently skipped invalid asset hashes instead of failing validation; no native extraction or classpath helper existed in `rustxcraft-resources`.
- `crates/rustxcraft-resources/src/java_bootstrap.rs`: bypassed `Downloader` via raw unretried `ureq::get`, ignored `"directory"` and `"link"` manifest entries, and leaked `temp_java_dir` when compiler validation failed.
- `crates/rustxcraft-resources/src/windows_paths.rs`: `RustxCraftPaths::resolve` ignored `RUSTXCRAFT_CACHE`.

### 2.5 Broken Root Workspace Manifest After Archive Move
- Root `Cargo.toml` still listed `"xtask"` in `members` and `"third_party/*"` in `exclude` / `[patch.crates-io]` after those folders were moved under `archive/`.
