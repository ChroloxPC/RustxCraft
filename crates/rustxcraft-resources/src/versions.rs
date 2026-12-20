//! Mojang version manifest caching, complete version metadata deserialization,
//! and version installation state inspection.

use crate::downloader::{Downloader, write_atomic};
use crate::pins::{
    ManifestVersion, MojangSources, VersionFilter, VersionKind, VersionManifest, is_valid_sha1_hex,
    sha1_file, sha1_hex, validate_version_id,
};
use crate::planner::{ResourcePlan, TargetPlatform, WantedResources};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{SystemTime, UNIX_EPOCH};

/// Default TTL for cached `version_manifest_v2.json` before attempting a network refresh.
pub const DEFAULT_MANIFEST_TTL_SECS: u64 = 300;

/// Origin of a loaded Mojang version manifest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ManifestSource {
    Live,
    CacheFresh,
    CacheFallback,
}

/// Result of loading `version_manifest_v2.json`, preserving refresh errors when falling back to cache.
#[derive(Clone, Debug)]
pub struct ManifestLoadResult {
    pub manifest: VersionManifest,
    pub source: ManifestSource,
    pub fetched_at_unix: u64,
    pub refresh_error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ManifestCacheMeta {
    saved_at_unix: u64,
    url: String,
    version_count: usize,
}

/// Manages local caching and live refreshing of Mojang's `version_manifest_v2.json`.
#[derive(Clone, Debug)]
pub struct ManifestCache {
    pub manifest_path: PathBuf,
    pub meta_path: PathBuf,
}

impl ManifestCache {
    /// Creates a manifest cache rooted under `cache_dir/mojang/`.
    pub fn in_cache_dir(cache_dir: &Path) -> Self {
        let dir = cache_dir.join("mojang");
        Self {
            manifest_path: dir.join("version_manifest_v2.json"),
            meta_path: dir.join("version_manifest_v2.meta.json"),
        }
    }

    /// Loads Mojang's version manifest, using cache when fresh or falling back safely with an
    /// explicit `refresh_error` if network retrieval fails and a valid cached manifest exists.
    pub fn load(
        &self,
        sources: &MojangSources,
        downloader: &Downloader,
        force_refresh: bool,
        ttl_secs: u64,
        cancel: &AtomicBool,
    ) -> Result<ManifestLoadResult, String> {
        let now = unix_now();
        let cached = self.read_cached(now);

        if !force_refresh
            && let Some((manifest, saved_at)) = &cached
            && now >= *saved_at
            && now.saturating_sub(*saved_at) < ttl_secs
        {
            return Ok(ManifestLoadResult {
                manifest: manifest.clone(),
                source: ManifestSource::CacheFresh,
                fetched_at_unix: *saved_at,
                refresh_error: None,
            });
        }

        let live_res = (|| -> Result<VersionManifest, String> {
            let bytes = downloader.fetch_metadata_checked(
                &sources.version_manifest_url,
                "Mojang version manifest v2",
                cancel,
            )?;
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| format!("Mojang version manifest is not valid UTF-8: {e}"))?;
            let manifest = VersionManifest::parse(text)?;
            write_atomic(&self.manifest_path, text.as_bytes())?;
            let meta = ManifestCacheMeta {
                saved_at_unix: now,
                url: sources.version_manifest_url.clone(),
                version_count: manifest.versions.len(),
            };
            if let Ok(meta_bytes) = serde_json::to_vec_pretty(&meta) {
                let _ = write_atomic(&self.meta_path, &meta_bytes);
            }
            Ok(manifest)
        })();

        match live_res {
            Ok(manifest) => Ok(ManifestLoadResult {
                manifest,
                source: ManifestSource::Live,
                fetched_at_unix: now,
                refresh_error: None,
            }),
            Err(err) => {
                if let Some((manifest, saved_at)) = cached {
                    Ok(ManifestLoadResult {
                        manifest,
                        source: ManifestSource::CacheFallback,
                        fetched_at_unix: saved_at,
                        refresh_error: Some(err),
                    })
                } else {
                    Err(format!(
                        "Failed fetching Mojang version manifest and no valid local cache exists: {err}"
                    ))
                }
            }
        }
    }

    fn read_cached(&self, fallback_ts: u64) -> Option<(VersionManifest, u64)> {
        let text = fs::read_to_string(&self.manifest_path).ok()?;
        let manifest = VersionManifest::parse(&text).ok()?;
        let saved_at = fs::read_to_string(&self.meta_path)
            .ok()
            .and_then(|s| serde_json::from_str::<ManifestCacheMeta>(&s).ok())
            .map(|m| m.saved_at_unix)
            .unwrap_or(fallback_ts);
        Some((manifest, saved_at))
    }
}

/// Java requirement extracted from a Minecraft version's metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JavaRequirement {
    pub major_version: u32,
    pub component: String,
    pub derived_from_metadata: bool,
}

/// Polymorphic argument value in modern Mojang `arguments` arrays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentValue {
    Single(String),
    Many(Vec<String>),
}

/// Argument item in Mojang's `arguments.game` or `arguments.jvm` array.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentEntry {
    Simple(String),
    Conditional {
        #[serde(default)]
        rules: Vec<Value>,
        value: ArgumentValue,
    },
}

/// Modern Mojang `arguments` structure.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VersionArguments {
    #[serde(default)]
    pub game: Vec<ArgumentEntry>,
    #[serde(default)]
    pub jvm: Vec<ArgumentEntry>,
}

/// Download descriptor inside version metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadDescriptor {
    pub url: String,
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub size: Option<u64>,
}

/// Client/server downloads section in version metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionDownloads {
    #[serde(default)]
    pub client: Option<DownloadDescriptor>,
    #[serde(default)]
    pub server: Option<DownloadDescriptor>,
    #[serde(default)]
    pub client_mappings: Option<DownloadDescriptor>,
    #[serde(default)]
    pub server_mappings: Option<DownloadDescriptor>,
}

/// Asset index descriptor in version metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndexRef {
    pub id: String,
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub total_size: Option<u64>,
    pub url: String,
}

/// Java version requirement block in version metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersionSpec {
    pub component: String,
    pub major_version: u32,
}

/// Complete deserialized Mojang `<version>.json` metadata supporting modern and legacy formats.
#[derive(Clone, Debug)]
pub struct VersionMetadata {
    pub id: String,
    pub kind: VersionKind,
    pub main_class: String,
    pub assets: Option<String>,
    pub asset_index: Option<AssetIndexRef>,
    pub downloads: VersionDownloads,
    pub libraries: Vec<Value>,
    pub java_version: Option<JavaVersionSpec>,
    pub logging: Option<Value>,
    pub arguments: Option<VersionArguments>,
    pub minecraft_arguments: Option<String>,
    pub inherits_from: Option<String>,
    pub jar: Option<String>,
    pub compliance_level: Option<u32>,
    pub raw: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawVersionMetadata {
    id: String,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    main_class: String,
    #[serde(default)]
    assets: Option<String>,
    #[serde(default)]
    asset_index: Option<AssetIndexRef>,
    #[serde(default)]
    downloads: VersionDownloads,
    #[serde(default)]
    libraries: Vec<Value>,
    #[serde(default)]
    java_version: Option<JavaVersionSpec>,
    #[serde(default)]
    logging: Option<Value>,
    #[serde(default)]
    arguments: Option<VersionArguments>,
    #[serde(default)]
    minecraft_arguments: Option<String>,
    #[serde(default)]
    inherits_from: Option<String>,
    #[serde(default)]
    jar: Option<String>,
    #[serde(default)]
    compliance_level: Option<u32>,
}

impl VersionMetadata {
    /// Parses and validates version metadata JSON, optionally verifying `id == expected_id`.
    pub fn parse(bytes: &[u8], expected_id: Option<&str>) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("Version metadata JSON was empty".into());
        }
        let raw: Value = serde_json::from_slice(bytes)
            .map_err(|e| format!("Invalid version metadata JSON: {e}"))?;
        let parsed: RawVersionMetadata = serde_json::from_value(raw.clone())
            .map_err(|e| format!("Malformed version metadata fields: {e}"))?;
        validate_version_id(&parsed.id)?;
        if let Some(expected) = expected_id
            && parsed.id != expected
        {
            return Err(format!(
                "Version metadata ID mismatch: expected {expected:?}, got {:?}",
                parsed.id
            ));
        }
        Ok(Self {
            id: parsed.id,
            kind: VersionKind::parse(&parsed.kind),
            main_class: parsed.main_class,
            assets: parsed.assets,
            asset_index: parsed.asset_index,
            downloads: parsed.downloads,
            libraries: parsed.libraries,
            java_version: parsed.java_version,
            logging: parsed.logging,
            arguments: parsed.arguments,
            minecraft_arguments: parsed.minecraft_arguments,
            inherits_from: parsed.inherits_from,
            jar: parsed.jar,
            compliance_level: parsed.compliance_level,
            raw,
        })
    }

    /// Reads and validates `<minecraft_dir>/versions/<id>/<id>.json`.
    pub fn from_file(path: &Path, expected_id: Option<&str>) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&bytes, expected_id)
    }

    /// Returns the Java requirement declared by this version's metadata.
    /// Pre-1.17 versions that omit `javaVersion` legitimately run on Java 8 (`jre-legacy`).
    pub fn java_requirement(&self) -> JavaRequirement {
        match &self.java_version {
            Some(spec) => JavaRequirement {
                major_version: spec.major_version,
                component: spec.component.clone(),
                derived_from_metadata: true,
            },
            None => JavaRequirement {
                major_version: 8,
                component: "jre-legacy".into(),
                derived_from_metadata: false,
            },
        }
    }

    /// True if Mojang distributes obfuscation mappings (`client_mappings` / `server_mappings`)
    /// rather than unobfuscated jars.
    pub fn has_obfuscation_mappings(&self) -> bool {
        self.downloads.client_mappings.is_some() || self.downloads.server_mappings.is_some()
    }
}

/// Lifecycle state of a Minecraft version on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallState {
    Available,
    Installing,
    Installed,
    Incomplete,
    Failed,
}

/// Persisted installation state record written inside `<minecraft_dir>/versions/<id>/.install-state.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallStateRecord {
    pub version: String,
    pub state: InstallState,
    pub manifest_sha1: Option<String>,
    pub java_major: Option<u32>,
    pub files_verified: usize,
    pub last_error: Option<String>,
    pub updated_at_unix: u64,
}

pub(crate) const INSTALL_STATE_FILE: &str = ".install-state.json";

/// Writes `<minecraft_dir>/versions/<id>/.install-state.json` atomically.
pub fn write_install_state(
    minecraft_dir: &Path,
    record: &InstallStateRecord,
) -> Result<(), String> {
    validate_version_id(&record.version)?;
    let path = minecraft_dir
        .join("versions")
        .join(&record.version)
        .join(INSTALL_STATE_FILE);
    let bytes = serde_json::to_vec_pretty(record).map_err(|e| e.to_string())?;
    write_atomic(&path, &bytes)
}

/// Reads `<minecraft_dir>/versions/<id>/.install-state.json` if present and valid.
pub fn read_install_state(minecraft_dir: &Path, version_id: &str) -> Option<InstallStateRecord> {
    validate_version_id(version_id).ok()?;
    let path = minecraft_dir
        .join("versions")
        .join(version_id)
        .join(INSTALL_STATE_FILE);
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Detailed verification report of an on-disk version directory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionDiskStatus {
    pub id: String,
    pub state: InstallState,
    pub metadata_valid: bool,
    pub client_jar_valid: bool,
    pub libraries_missing: usize,
    pub assets_missing: usize,
    pub issues: Vec<String>,
}

/// Inspects a version directory on disk and computes its true [`InstallState`] without blindly
/// trusting `.installed` or `.downloaded` markers.
pub fn inspect_version_disk(
    minecraft_dir: &Path,
    version_id: &str,
    platform: &TargetPlatform,
    wanted: WantedResources,
) -> VersionDiskStatus {
    let mut issues = Vec::new();
    if let Err(err) = validate_version_id(version_id) {
        return VersionDiskStatus {
            id: version_id.to_owned(),
            state: InstallState::Failed,
            metadata_valid: false,
            client_jar_valid: false,
            libraries_missing: 0,
            assets_missing: 0,
            issues: vec![err],
        };
    }

    let recorded = read_install_state(minecraft_dir, version_id);
    let vdir = minecraft_dir.join("versions").join(version_id);
    let json_path = vdir.join(format!("{version_id}.json"));
    let jar_path = vdir.join(format!("{version_id}.jar"));

    if !vdir.exists() {
        return VersionDiskStatus {
            id: version_id.to_owned(),
            state: InstallState::Available,
            metadata_valid: false,
            client_jar_valid: false,
            libraries_missing: 0,
            assets_missing: 0,
            issues,
        };
    }

    let meta = match VersionMetadata::from_file(&json_path, Some(version_id)) {
        Ok(m) => m,
        Err(err) => {
            issues.push(format!("Missing or invalid version JSON: {err}"));
            let state = match recorded.as_ref().map(|r| r.state) {
                Some(InstallState::Installing) => InstallState::Installing,
                Some(InstallState::Failed) => InstallState::Failed,
                _ => InstallState::Incomplete,
            };
            return VersionDiskStatus {
                id: version_id.to_owned(),
                state,
                metadata_valid: false,
                client_jar_valid: false,
                libraries_missing: 0,
                assets_missing: 0,
                issues,
            };
        }
    };

    let Ok(pins) = crate::pins::VersionPins::from_version_json(version_id, None, None, &meta.raw)
    else {
        issues.push("Failed extracting download pins from version metadata".into());
        return VersionDiskStatus {
            id: version_id.to_owned(),
            state: InstallState::Failed,
            metadata_valid: false,
            client_jar_valid: false,
            libraries_missing: 0,
            assets_missing: 0,
            issues,
        };
    };

    let mut plan = match ResourcePlan::from_version_json(
        &pins,
        &meta.raw,
        minecraft_dir,
        platform,
        WantedResources {
            server_jar: false,
            libraries: wanted.libraries,
            logging: wanted.logging,
            assets: wanted.assets,
        },
    ) {
        Ok(p) => p,
        Err(err) => {
            issues.push(err);
            return VersionDiskStatus {
                id: version_id.to_owned(),
                state: InstallState::Failed,
                metadata_valid: true,
                client_jar_valid: false,
                libraries_missing: 0,
                assets_missing: 0,
                issues,
            };
        }
    };

    let client_jar_valid = match &meta.downloads.client {
        Some(client) if is_valid_sha1_hex(&client.sha1) => {
            sha1_file(&jar_path).is_some_and(|h| h.eq_ignore_ascii_case(&client.sha1))
        }
        _ => fs::metadata(&jar_path).is_ok_and(|m| m.is_file() && m.len() > 0),
    };
    if !client_jar_valid {
        issues.push(format!(
            "Client JAR missing or failed SHA-1 verification: {}",
            jar_path.display()
        ));
    }

    let mut libraries_missing = 0usize;
    for item in &plan.items {
        if item.path == jar_path {
            continue;
        }
        let ok = if item.sha1.is_empty() {
            fs::metadata(&item.path).is_ok_and(|m| m.is_file() && m.len() > 0)
        } else {
            sha1_file(&item.path).is_some_and(|h| h.eq_ignore_ascii_case(&item.sha1))
        };
        if !ok {
            libraries_missing += 1;
        }
    }
    if libraries_missing > 0 {
        issues.push(format!(
            "{libraries_missing} library/logging file(s) missing or corrupt"
        ));
    }

    let mut assets_missing = 0usize;
    if wanted.assets
        && let (Some(idx_path), Some(idx_sha1)) = (&plan.asset_index_path, &plan.asset_index_sha1)
    {
        match fs::read(idx_path) {
            Ok(bytes) if sha1_hex(&bytes).eq_ignore_ascii_case(idx_sha1) => {
                match serde_json::from_slice::<Value>(&bytes) {
                    Ok(idx_json) => {
                        let before = plan.items.len();
                        if let Err(err) = plan.append_asset_index(
                            &idx_json,
                            minecraft_dir,
                            &MojangSources::live(),
                        ) {
                            issues.push(err);
                            assets_missing += 1;
                        } else {
                            for asset in &plan.items[before..] {
                                if !sha1_file(&asset.path)
                                    .is_some_and(|h| h.eq_ignore_ascii_case(&asset.sha1))
                                {
                                    assets_missing += 1;
                                }
                            }
                            if assets_missing > 0 {
                                issues.push(format!(
                                    "{assets_missing} asset object(s) missing or corrupt"
                                ));
                            }
                        }
                    }
                    Err(err) => {
                        assets_missing += 1;
                        issues.push(format!("Corrupt asset index JSON: {err}"));
                    }
                }
            }
            _ => {
                assets_missing += 1;
                issues.push(format!(
                    "Asset index missing or failed SHA-1 verification: {}",
                    idx_path.display()
                ));
            }
        }
    }

    let state = if let Some(rec) = recorded.as_ref()
        && rec.state == InstallState::Installing
        && !issues.is_empty()
    {
        InstallState::Installing
    } else if issues.is_empty() {
        if recorded
            .as_ref()
            .is_some_and(|r| r.state == InstallState::Failed)
        {
            InstallState::Failed
        } else {
            InstallState::Installed
        }
    } else if recorded
        .as_ref()
        .is_some_and(|r| r.state == InstallState::Failed)
    {
        InstallState::Failed
    } else {
        InstallState::Incomplete
    };

    VersionDiskStatus {
        id: version_id.to_owned(),
        state,
        metadata_valid: true,
        client_jar_valid,
        libraries_missing,
        assets_missing,
        issues,
    }
}

/// Lists all version directories present in `<minecraft_dir>/versions/` sorted newest-detected first,
/// deduplicated and verified against disk state.
pub fn scan_local_versions(
    minecraft_dir: &Path,
    platform: &TargetPlatform,
) -> Vec<VersionDiskStatus> {
    let versions_dir = minecraft_dir.join("versions");
    let Ok(entries) = fs::read_dir(&versions_dir) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if validate_version_id(&name).is_ok() && seen.insert(name.clone()) {
            ids.push(name);
        }
    }
    ids.sort();
    ids.into_iter()
        .map(|id| inspect_version_disk(minecraft_dir, &id, platform, WantedResources::default()))
        .collect()
}

/// Combined catalog entry merging Mojang manifest metadata and local disk state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub kind: VersionKind,
    pub release_time: String,
    pub is_latest_release: bool,
    pub is_latest_snapshot: bool,
    pub install_state: InstallState,
    pub url: String,
    pub sha1: String,
}

/// Builds a unified version catalog combining Mojang's manifest and local disk statuses,
/// deduplicating any duplicate version IDs.
pub fn build_catalog(
    manifest: &VersionManifest,
    filter: &VersionFilter,
    minecraft_dir: &Path,
    platform: &TargetPlatform,
) -> Vec<CatalogEntry> {
    let local_map: HashMap<String, InstallState> = scan_local_versions(minecraft_dir, platform)
        .into_iter()
        .map(|s| (s.id, s.state))
        .collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in manifest.filter(filter) {
        if !seen.insert(entry.id.clone()) {
            continue;
        }
        out.push(catalog_entry_from(manifest, entry, &local_map));
    }
    out
}

fn catalog_entry_from(
    manifest: &VersionManifest,
    entry: &ManifestVersion,
    local_map: &HashMap<String, InstallState>,
) -> CatalogEntry {
    CatalogEntry {
        id: entry.id.clone(),
        kind: entry.version_kind(),
        release_time: entry.release_time.clone(),
        is_latest_release: entry.id == manifest.latest.release,
        is_latest_snapshot: entry.id == manifest.latest.snapshot,
        install_state: local_map
            .get(&entry.id)
            .copied()
            .unwrap_or(InstallState::Available),
        url: entry.url.clone(),
        sha1: entry.sha1.clone(),
    }
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pins::LatestVersions;
    use tempfile::tempdir;

    fn sample_manifest() -> VersionManifest {
        VersionManifest {
            latest: LatestVersions {
                release: "26.4.1".into(),
                snapshot: "26w50a".into(),
            },
            versions: vec![
                ManifestVersion {
                    id: "26w50a".into(),
                    kind: "snapshot".into(),
                    url: "https://piston-meta.mojang.com/v1/packages/s/26w50a.json".into(),
                    time: "2026-12-18T12:00:00+00:00".into(),
                    release_time: "2026-12-18T12:00:00+00:00".into(),
                    sha1: "a".repeat(40),
                    compliance_level: Some(1),
                },
                ManifestVersion {
                    id: "26.4.1".into(),
                    kind: "release".into(),
                    url: "https://piston-meta.mojang.com/v1/packages/r/26.4.1.json".into(),
                    time: "2026-12-17T14:36:40+00:00".into(),
                    release_time: "2026-12-17T14:36:40+00:00".into(),
                    sha1: "b".repeat(40),
                    compliance_level: Some(1),
                },
                ManifestVersion {
                    id: "b1.7.3".into(),
                    kind: "old_beta".into(),
                    url: "https://piston-meta.mojang.com/v1/packages/b/b1.7.3.json".into(),
                    time: "2011-07-07T22:00:00+00:00".into(),
                    release_time: "2011-07-07T22:00:00+00:00".into(),
                    sha1: "c".repeat(40),
                    compliance_level: Some(0),
                },
            ],
        }
    }

    #[test]
    fn resolves_latest_snapshot_historical_and_filters_without_mixing_kinds() {
        let m = sample_manifest();
        assert_eq!(m.resolve("latest").unwrap().id, "26.4.1");
        assert_eq!(m.resolve("latest-snapshot").unwrap().id, "26w50a");
        assert_eq!(
            m.resolve("b1.7.3").unwrap().version_kind(),
            VersionKind::OldBeta
        );
        assert_eq!(m.historical_releases().len(), 0);
        assert!(m.resolve("99.99.99").is_err());

        let rel = m.filter(&VersionFilter::releases_only());
        assert_eq!(rel.len(), 1);
        assert_eq!(rel[0].id, "26.4.1");

        let query_filter = VersionFilter {
            query: Some("b1.7".into()),
            ..VersionFilter::all()
        };
        let found = m.filter(&query_filter);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "b1.7.3");
    }

    #[test]
    fn parses_modern_and_legacy_version_metadata_and_java_requirements() {
        let modern = br#"{
            "id": "26.4.1",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "javaVersion": {"component": "java-runtime-epsilon", "majorVersion": 25},
            "arguments": {
                "game": ["--username", "${auth_player_name}", {"rules": [{"action": "allow", "features": {"is_demo_user": true}}], "value": "--demo"}],
                "jvm": ["-Xmx2G", {"rules": [{"action": "allow", "os": {"name": "windows"}}], "value": ["-XX:HeapDumpPath=MojangTricksIntelDriversForPerformance_javaw.exe_minecraft.exe.heapdump"]}]
            },
            "downloads": {
                "client": {"url": "https://piston-data.mojang.com/c.jar", "sha1": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "size": 100}
            },
            "libraries": []
        }"#;
        let meta = VersionMetadata::parse(modern, Some("26.4.1")).unwrap();
        assert_eq!(meta.java_requirement().major_version, 25);
        assert_eq!(meta.java_requirement().component, "java-runtime-epsilon");
        assert!(meta.arguments.is_some());

        let legacy = br#"{
            "id": "1.12.2",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "minecraftArguments": "--username ${auth_player_name} --version ${version_name}",
            "downloads": {
                "client": {"url": "https://launcher.mojang.com/c.jar", "sha1": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "size": 50}
            },
            "libraries": []
        }"#;
        let leg = VersionMetadata::parse(legacy, Some("1.12.2")).unwrap();
        assert_eq!(leg.java_requirement().major_version, 8);
        assert_eq!(leg.java_requirement().component, "jre-legacy");
        assert!(!leg.java_requirement().derived_from_metadata);
        assert!(leg.minecraft_arguments.is_some());
    }

    #[test]
    fn manifest_cache_falls_back_with_refresh_error_and_rejects_empty_responses() {
        let dir = tempdir().unwrap();
        let cache = ManifestCache::in_cache_dir(dir.path());
        let downloader = Downloader::new(Default::default());
        let cancel = AtomicBool::new(false);

        let manifest_json = serde_json::to_string(&sample_manifest()).unwrap();
        fs::create_dir_all(cache.manifest_path.parent().unwrap()).unwrap();
        fs::write(&cache.manifest_path, &manifest_json).unwrap();

        let bad_sources = MojangSources {
            meta_base: "http://127.0.0.1:9".into(),
            version_manifest_url: "http://127.0.0.1:9/manifest.json".into(),
            resources_base: "http://127.0.0.1:9".into(),
        };
        let loaded = cache
            .load(&bad_sources, &downloader, true, 0, &cancel)
            .unwrap();
        assert_eq!(loaded.source, ManifestSource::CacheFallback);
        assert!(loaded.refresh_error.is_some());
        assert_eq!(loaded.manifest.latest.release, "26.4.1");

        assert!(VersionManifest::parse("").is_err());
        assert!(
            VersionManifest::parse(r#"{"latest":{"release":"","snapshot":""},"versions":[]}"#)
                .is_err()
        );
    }
}
