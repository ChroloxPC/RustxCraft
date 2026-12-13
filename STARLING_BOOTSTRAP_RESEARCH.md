# Starling Game Bootstrap & Feature Research

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**Inspected Upstream:** `starling-client/starling` (`f7104d9e49`, branch `starling`) vs `sparker2k9/RustxCraft` (`01340c10`, branch `main`)

---

## 1. Executive Summary of Findings

Reverse-engineering `starling-client/starling` establishes two crucial facts:

1. **Starling does not pull game files from an unofficial or pirated mirror.**
   - `crates/starling-account/src/files.rs` fetches Minecraft: Java Edition `26.3` strictly from Mojang's official infrastructure (`https://piston-meta.mojang.com` and `https://resources.download.minecraft.net`), cryptographically pinned against `research-lock.json`.
   - Unlike RustxCraft (`launcher/src/backend.rs` + `launcher/src/account.rs`), Starling does **not** gate Mojang downloads behind a Microsoft ownership check (`entitlements/mcstore`). In `crates/horizon-client/src/accounts.rs::download_files()`, both signed-in Microsoft users and offline-profile users can trigger official resource acquisition and local preparation.
2. **Starling's multiplayer difference is profile & launch-policy separation, not protocol forgery.**
   - Both Starling (`horizon-client`) and RustxCraft (`rustxcraft-client`) share the underlying Horizon networking login loop (`net.rs`): when a server's `LoginHello` packet has `should_authenticate == false` (an offline-mode / cracked / LAN server), the client skips Mojang's `joinServer` session call and proceeds with encryption and login. When `should_authenticate == true` (online-mode server), an authenticated Microsoft session is required.
   - RustxCraft's launcher (`launcher/src/account.rs`, `launcher/src/developer_offline.rs`) intentionally blocked launching without an owning Microsoft account and restricted offline mode to `--developer-single-player` (which `crates/rustxcraft-client/src/game/interface/developer_launch.rs` rejects for `--server` and LAN hosting).
   - Starling (`crates/starling-account/src/profiles.rs`) maintains explicit `Player::Account(Account)` and `Player::Offline(String)` profiles, never forging `AuthSession` for offline players, allowing offline profiles to play single-player, LAN, and offline-mode servers (`online-mode=false`).

---

## 2. Complete Starling Bootstrap Pipeline Trace

### 2.1 Pinning & Metadata (`research-lock.json`, `crates/starling-account/src/files.rs`)
- `Pins::starling()` embeds `research-lock.json` at compile time (`include_str!("../../../research-lock.json")`):
  - `minecraft.version`: `"26.3"`
  - `minecraft.manifest_sha1`: `"11f1aefe473eefba0af62e3286c33b692807b2eb"`
  - `minecraft.accepted_manifest_sha1`: array of republished Mojang `26.3.json` hashes (differing only in `assetIndex` for translations)
  - `minecraft.accepted_asset_index_sha1`: array of valid `34.json` asset index hashes
  - `minecraft.client_sha1`: `"e877b6a07acd633fb3bb475002175cec036e7b87"`
  - `minecraft.server_sha1`: `"33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c"`
  - `minecraft.java_major`: `25`
- `files::download()` checks `versions/<v>/<v>.json`. If missing or its SHA-1 is not in `pins.manifests`, it fetches `{meta}/v1/packages/{sha1}/{v}.json`, verifies SHA-1, and writes atomically via `.part` + `sync_all()` + `rename()`.

### 2.2 Artifact Graph Construction (`files.rs::download`)
From the parsed version JSON (`Value`), Starling queues `Item { url, path, sha1, size }`:
1. **Client JAR**: `downloads.client` -> `versions/<v>/<v>.jar` (verified against `pins.client_sha1`).
2. **Server JAR** (when `Wanted.server == true`): `downloads.server` -> `versions/<v>/<v>-server.jar` (verified against `pins.server_sha1`).
   - *Key observation:* Starling downloads `server.jar` in the **same** unified `files::download` pass as `client.jar` and assets!
3. **Libraries** (when `Wanted.libraries == true`): filters `json["libraries"]` via `library_applies(library)` (evaluates Mojang `rules` array for OS match; Starling hardcodes `"linux"` for Android and skips `classifiers` native binaries). Rejects `path.contains("..")` and queues `libraries/<path>`.
4. **Asset Index & Objects** (when `Wanted.assets == true`):
   - Reads `json["assetIndex"]` (`id`, `url`, `sha1`), fetches/validates `assets/indexes/<id>.json`.
   - Iterates `objects["objects"]`, validates 40-char hex SHA-1 `hash`, queues `{resources}/{hash[..2]}/{hash}` -> `assets/objects/{hash[..2]}/{hash}`.
   - Sorts and deduplicates `items` by destination `path`.

### 2.3 Download Concurrency, Retries, Verification (`files.rs::fetch_all`, `fetch_checked`, `write_file`)
- **HTTP Client:** Shared `OnceLock<ureq::Agent>` with `timeout_connect = 20s`, `timeout_read = 60s`, `max_idle_connections_per_host(8)` to avoid TCP/TLS handshake exhaustion across thousands of small assets.
- **Concurrency:** `std::thread::scope` with `4` worker threads popping from a `Mutex<Vec<Item>>` queue.
- **Resume / Cache Skip:** Before downloading an item, computes `sha1_file(&item.path)`. If it matches `item.sha1`, skips transfer (`fetched = false`) and counts towards `Progress.bytes` (not `downloaded_bytes`).
- **Retry Policy:** `retrying()` allows up to `TRIES = 5` attempts with exponential backoff starting at `FIRST_WAIT = 1s` (`1s, 2s, 4s, 8s`). HTTP `>= 500` or `403 | 408 | 429` and transport/stream errors are `Failure::Again`; other 4xx codes or SHA-1 mismatches are `Failure::Final`.
- **Atomic Write:** Writes to `<path>.part`, calls `file.sync_all()`, closes handle, renames `<path>.part` -> `<path>`.
- **Completion Marker:** `crates/horizon-client/src/accounts.rs` writes `starling-files.json` (`{"version", "client", "server"}`) at `files_root()` once all items verify.

### 2.4 Temporary Java 25 Runtime & On-Device Preparation (`java.rs`, `preparer.rs`, `preparer_install.rs`)
- **Java Runtime (`crates/starling-account/src/java.rs`):**
  - Pinned Android OpenJDK 25 `.tar.xz` builds (`JRE25_ANDROID_ARM64`, `JRE25_ANDROID_ARM`, `JRE25_ANDROID_X86_64`) with exact `sha256` and `size`.
  - Streams to `.tar.xz.part`, validates exact byte count + SHA-256, decompresses via `lzma_rs::xz_decompress` + `tar::Archive`, rejects path traversal (`Component::ParentDir` / `RootDir`), writes `.starling-runtime` stamp.
  - On Windows, we **do not** use Android `AngelAuraMC`/`EclipseJRE` tarballs or `libstarling_java.so`/`LD_LIBRARY_PATH` shims; instead Windows uses local JDK 25 / Microsoft Store launcher runtime / Mojang's official `launchermeta.mojang.com` `windows-x64` / `windows-arm64` runtime manifest.
- **Preparation (`crates/horizon-client/src/preparer.rs`):**
  - Unpacks `prepare-kit.zip` (Java exporter sources/bundles) into `preparer/kit`, preserving `.local` incremental work cache (`reset_kit_sources`).
  - Runs `horizon_prepare::prepare()` (invoking Java exporters against `client.jar`, `server.jar`, `libraries`, `assets`) followed by `horizon_prepare::sounds()` and `horizon_prepare::check()`.
  - **Atomic Resource Activation (`preparer_install.rs::activate`):**
    - Recovers if `.<name>.starling-previous` exists and target is missing (interrupted swap).
    - Renames existing target -> `.<name>.starling-previous`, renames `made` -> `destination`, restores backup if the final rename fails, then removes backup.
  - **Post-Preparation Cleanup:**
    - Immediately deletes `jre25`, `kit/.local`, and `tmp` (`preparer.rs` lines 191-193).
    - Once the game loads prepared resources with `sounds.json` present, `preparer::drop_downloads()` -> `accounts::drop_files()` renames `minecraft/` -> `minecraft.dropped` and deletes the ~700 MB raw Mojang download cache.

### 2.5 The `.starling` Format & Archive Classifier (`crates/horizon-client/src/import.rs`, `packaging/android/AndroidManifest.xml`)
- `.starling` is **not** a proprietary binary container format; it is a file extension alias registered on Android for universal ZIP/PNG content sharing (`AndroidManifest.xml` lines 67-80).
- `import::classify()` identifies content by inspecting magic bytes and ZIP entry layout (at archive root `""` or single top-level directory `"<dir>/"`):
  1. **Skin (`Kind::Skin`)**: PNG magic header (`\x89PNG\r\n\x1a\n`).
  2. **Prepared Resources (`Kind::Resources`)**: contains `horizon-resources.json` (in RustxCraft: `rustxcraft-resources.json` or `horizon-resources.json`).
  3. **Native Mod (`Kind::NativeMod`)**: contains `horizon-native.json` or `.hmod`/`horizon-mod.toml` with native library metadata.
  4. **Mod (`Kind::Mod`)**: `.hmod` or `horizon-mod.toml`.
  5. **World (`Kind::World`)**: contains `level.dat` (extracted to `saves/`, skipping `session.lock`).
  6. **Data Pack (`Kind::DataPack`) vs Resource Pack (`Kind::ResourcePack`)**: contains `pack.mcmeta`; `data/` without `assets/` -> `datapacks/`, otherwise `resourcepacks/`.
  7. **Shader Pack (`Kind::ShaderPack`)**: contains `shaders/` -> `shaderpacks/`.
  8. **GPU Driver (`Kind::GpuDriver`)**: Android-only Turnip/custom Vulkan driver (`meta.json`); **not applicable to Windows**.

---

## 3. Comparison: RustxCraft vs Starling

| Capability | RustxCraft (`sparker2k9/RustxCraft`) | Starling (`starling-client/starling`) | RustxCraft Target Design |
|---|---|---|---|
| **Rust Engine (26.3)** | Full Windows/macOS/Linux engine (`rustxcraft-client`, `rustxcraft-server`, DX12/Vulkan `wgpu`, shaders, mods) | Android port (`horizon-client`, GLES/Vulkan, touch HUD) | Retain RustxCraft's native Windows engine |
| **Mojang Download Engine** | `launcher/src/mojang.rs` + `downloads.rs` (16 parallel files, HTTP/2/range chunks, retries, SHA-1) | `starling-account/src/files.rs` (4 threads, `client.jar` + `server.jar` + libs + assets) | Unified `rustxcraft-resources` (16-worker + range-capable or pooled HTTP, includes `server.jar`, works without owner gate) |
| **Owner Gate on Downloads/Play** | Strict owner gate blocks download & non-developer play | Allows Mojang download & offline play without MS account | Separate concerns: MS ownership verified for MS accounts; official Mojang bootstrap & offline profiles allowed for offline-mode/LAN |
| **Offline Profiles & Multiplayer** | Removed offline profiles; `--developer-single-player` blocks `--server` & LAN | `Player::Offline(name)` works on single-player, LAN, & `online-mode=false` servers | `rustxcraft-accounts` supports `Microsoft` (CredMan) + `Offline` profiles; launcher passes `--name` without `--developer-single-player` |
| **Resource Swap & Cleanup** | Writes directly to `.local/rustxcraft-client/<version>` | Atomic `.starling-previous` swap + temp JRE & raw download pruning | Atomic `.rustxcraft-previous` swap + configurable temp JRE & raw cache cleanup |
| **Archive Import** | Launcher modpack/MRPACK/pack import | Universal `.starling`/`.zip`/`.png` classifier (`import.rs`) | Clean-room `importer` in `rustxcraft-resources` supporting `.starling`, `.zip`, `.hmod`, `.mrpack`, `.png` (excluding Android GPU driver zips) |
