# Minecraft Version Management in RustxCraft

**Project:** RustxCraft  
**Creator:** chrolo

---

## Version Discovery & Manifest Source

Primary source: `https://piston-meta.mojang.com/mc/game/version_manifest_v2.json`

- Managed in `crates/rustxcraft-resources/src/versions.rs` (`ManifestCache`) and `launcher/src/minecraft_versions.rs`.
- Cached atomically at `<cache_dir>/mojang/version_manifest_v2.json` with metadata (`version_manifest_v2.meta.json`) recording fetch timestamp and version count.
- **No hardcoded Minecraft version**: `latest.release` (e.g. `26.4.1`) and `latest.snapshot` are resolved dynamically from Mojang's manifest.
- If live refresh fails and a valid cached manifest exists, `ManifestCache::load` returns `ManifestSource::CacheFallback` with `refresh_error: Some(...)` so callers never mistake a failed fetch for an empty list.

## Version Classifications

`VersionKind` (`crates/rustxcraft-resources/src/pins.rs`) preserves Mojang's categories without mixing them:
- `Release` (`"release"`)
- `Snapshot` (`"snapshot"`)
- `OldBeta` (`"old_beta"`)
- `OldAlpha` (`"old_alpha"`)
- `Other(String)` (future/experimental types preserved explicitly)

`VersionFilter` supports toggling releases, snapshots, `old_beta`, `old_alpha`, and case-insensitive substring search across IDs and kinds.

## Installation States (`InstallState`)

On-disk state in `<minecraft_dir>/versions/<id>/` is tracked in `.install-state.json` and cross-checked against actual verified artifacts by `inspect_version_disk`:
- `Available`: Not yet present on disk.
- `Installing`: Download/extraction currently in progress.
- `Installed`: Version JSON, client JAR (SHA-1), libraries, asset index, and asset objects all verified present and intact.
- `Incomplete`: Missing or corrupt files, or cancelled mid-transfer (recoverable on re-run).
- `Failed`: Installation encountered an error; never registered as `Installed`.

## Native Engine Compatibility Separation

`classify_engine_compatibility` (`crates/rustxcraft-resources/src/installer.rs`) separates:
1. **Downloadable**: Listed in Mojang's manifest.
2. **Installable**: Metadata and artifact downloads resolve and verify.
3. **Java Launchable**: Client JAR, libraries, `mainClass`, and compatible Java runtime exist for Java Edition launching.
4. **Native Engine Supported**: Matches RustxCraft's native Rust engine target (`research-lock.json` pinned unobfuscated release, `SCHEMA = 7`, `OUTPUT_VERSION = 5`, `launch_api = "0.1.1"`).

Downloading or installing newer/older releases such as `26.4.1` or `1.21.4` enables Java Edition installation/launching without falsely marking them as compatible with RustxCraft's native Rust engine.
