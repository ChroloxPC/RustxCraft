# Resource Download Architecture

**Project:** RustxCraft  
**Creator:** chrolo

---

## Official Distribution Infrastructure

- **Version Manifest & Metadata:** `https://piston-meta.mojang.com`
- **Client / Server / Runtime Artifacts:** `https://piston-data.mojang.com` (using metadata-supplied URLs)
- **Java Libraries:** `https://libraries.minecraft.net` (plus per-library `url` overrides for Maven coordinates)
- **Asset Objects:** `https://resources.download.minecraft.net/{hash[..2]}/{hash}`

## Download Engine (`crates/rustxcraft-resources/src/downloader.rs`)

- **Concurrency:** Bounded worker pool (`DEFAULT_CONCURRENCY = 16`, configurable per `InstallOptions` / `DownloadConfig`).
- **Timeouts & Retries:** 15s connect timeout, 60s read timeout, up to 5 retries with exponential backoff (500ms initial, 30s cap) and `Retry-After` support on HTTP `403`, `408`, `429`, and `5xx`.
- **Validation:**
  - Enforces `https://` for remote URLs (loopback `http://` permitted for local deterministic tests).
  - Metadata fetches (`fetch_metadata_checked`) reject 0-byte bodies, HTML responses (`text/html`), and truncated `Content-Length`.
  - Artifact downloads stream directly to `<dest>.part` on disk, support `Range: bytes=<offset>-` resume on HTTP `206 Partial Content` with validated `Content-Range`, reject 0-byte files unless `size == Some(0)`, and verify exact byte size and lowercase SHA-1 before atomic rename.
  - Existing valid files matching size + SHA-1 on disk are skipped cleanly.
  - Cancellation (`AtomicBool`) stops workers between/during chunks cleanly without marking incomplete installs as complete.

## Asset & Library Planning (`crates/rustxcraft-resources/src/planner.rs`)

- Evaluates Mojang `rules[]` (`os.name` including `-arm64` suffixes, `os.arch`, `features`) and `-natives-<os>` architecture matching so only the target platform's libraries/natives are queued.
- Supports both modern `downloads.artifact` / `downloads.classifiers` entries and legacy Maven-only `name` coordinates (`maven_relative_path`).
- Extracts native archives via `extract_natives`, cleaning stale files first, honoring `extract.exclude` prefixes, and rejecting path-traversal entries (`ZipArchive::enclosed_name()`).
- Validates every asset index object SHA-1 strictly and deduplicates shared asset hashes.

## Java Runtime Management (`crates/rustxcraft-resources/src/java_bootstrap.rs`)

- Reads `javaVersion.majorVersion` and `javaVersion.component` dynamically from `<version>.json` (falling back to Java 8 / `jre-legacy` only when pre-1.17 metadata omits `javaVersion`).
- Discovers local JDKs/JREs across `JAVA_HOME`, `PATH`, OS standard JVM directories, and launcher runtime stores via `detect_available_javas` / `inspect_java_home`.
- Falls back to downloading Mojang's runtime manifest (SHA-1 verified via `Downloader`), creating directories, fetching runtime files, setting executable permissions, and safely validating Unix symlinks (`link_stays_inside`).
