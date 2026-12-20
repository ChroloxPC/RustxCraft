//! Mojang version manifests, `research-lock.json` pins, and safe relative path validation.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// Official Mojang Piston Meta base URL.
pub const PISTON_META_BASE: &str = "https://piston-meta.mojang.com";
/// Official Mojang Piston Data base URL.
pub const PISTON_DATA_BASE: &str = "https://piston-data.mojang.com";
/// Official Mojang version manifest v2 URL.
pub const VERSION_MANIFEST_V2_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
/// Official Mojang asset objects base URL.
pub const RESOURCES_BASE: &str = "https://resources.download.minecraft.net";
/// Official Mojang libraries Maven repository base URL.
pub const LIBRARIES_BASE: &str = "https://libraries.minecraft.net";

/// Source endpoints used for downloading official Minecraft files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MojangSources {
    pub meta_base: String,
    pub version_manifest_url: String,
    pub resources_base: String,
}

impl Default for MojangSources {
    fn default() -> Self {
        Self::live()
    }
}

impl MojangSources {
    /// Returns Mojang's official production endpoints.
    pub fn live() -> Self {
        Self {
            meta_base: PISTON_META_BASE.to_owned(),
            version_manifest_url: VERSION_MANIFEST_V2_URL.to_owned(),
            resources_base: RESOURCES_BASE.to_owned(),
        }
    }

    /// URL for a pinned version JSON identified by its SHA-1 and version ID.
    pub fn pinned_version_json_url(&self, sha1: &str, version: &str) -> String {
        format!(
            "{}/v1/packages/{sha1}/{version}.json",
            self.meta_base.trim_end_matches('/')
        )
    }

    /// URL for an asset object identified by its 40-character SHA-1 hash.
    pub fn asset_object_url(&self, hash: &str) -> String {
        format!(
            "{}/{}/{hash}",
            self.resources_base.trim_end_matches('/'),
            &hash[..2]
        )
    }

    /// Resolves a Maven artifact download URL from a relative path and optional repository override.
    pub fn library_url(&self, repo_base: Option<&str>, relative_path: &str) -> String {
        let base = repo_base
            .map(str::trim)
            .filter(|b| !b.is_empty())
            .unwrap_or(LIBRARIES_BASE)
            .trim_end_matches('/');
        format!("{base}/{}", relative_path.trim_start_matches('/'))
    }
}

/// Cryptographic pins read from `research-lock.json` or resolved from `version_manifest_v2.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionPins {
    pub version: String,
    /// Accepted SHA-1 digests for `<version>.json` (primary first).
    pub manifests: Vec<String>,
    /// Optional explicit URL for `<version>.json` (used when resolving arbitrary versions from manifest v2).
    pub manifest_url: Option<String>,
    /// Expected client JAR SHA-1, or empty when derived from the verified version JSON.
    pub client_sha1: String,
    /// Expected server JAR SHA-1, or empty when derived from the verified version JSON.
    pub server_sha1: String,
    pub java_major: u32,
}

impl VersionPins {
    /// Parses `research-lock.json` JSON text.
    pub fn from_lock_str(text: &str) -> Result<Self, String> {
        let root: Value =
            serde_json::from_str(text).map_err(|e| format!("Invalid research-lock.json: {e}"))?;
        Self::from_lock_value(&root)
    }

    /// Reads `research-lock.json` from `repo_root`.
    pub fn from_lock_dir(repo_root: &Path) -> Result<Self, String> {
        let path = repo_root.join("research-lock.json");
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_lock_str(&text)
    }

    /// Parses pins from a `research-lock.json` JSON object.
    pub fn from_lock_value(root: &Value) -> Result<Self, String> {
        let mc = root
            .get("minecraft")
            .ok_or("research-lock.json missing 'minecraft' object")?;
        let version = mc
            .get("version")
            .and_then(Value::as_str)
            .ok_or("research-lock.json missing 'minecraft.version'")?;
        validate_version_id(version)?;

        let primary = mc
            .get("manifest_sha1")
            .and_then(Value::as_str)
            .ok_or("research-lock.json missing 'minecraft.manifest_sha1'")?;
        let mut manifests = vec![primary.to_ascii_lowercase()];
        if let Some(extra) = mc.get("accepted_manifest_sha1").and_then(Value::as_array) {
            for item in extra.iter().filter_map(Value::as_str) {
                let lower = item.to_ascii_lowercase();
                if !manifests.contains(&lower) {
                    manifests.push(lower);
                }
            }
        }
        let client_sha1 = mc
            .get("client_sha1")
            .and_then(Value::as_str)
            .ok_or("research-lock.json missing 'minecraft.client_sha1'")?
            .to_ascii_lowercase();
        let server_sha1 = mc
            .get("server_sha1")
            .and_then(Value::as_str)
            .ok_or("research-lock.json missing 'minecraft.server_sha1'")?
            .to_ascii_lowercase();
        let java_major = mc
            .get("java_major")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(25);

        Ok(Self {
            version: version.to_owned(),
            manifests,
            manifest_url: None,
            client_sha1,
            server_sha1,
            java_major,
        })
    }

    /// Constructs pins for an unpinned version listed in Mojang's `version_manifest_v2.json`.
    /// Note: prefer [`Self::from_version_json`] once the version metadata has been retrieved so
    /// `java_major` reflects the release's actual requirement instead of a fallback.
    pub fn from_manifest_entry(entry: &ManifestVersion) -> Result<Self, String> {
        validate_version_id(&entry.id)?;
        Ok(Self {
            version: entry.id.clone(),
            manifests: vec![entry.sha1.to_ascii_lowercase()],
            manifest_url: Some(entry.url.clone()),
            client_sha1: String::new(),
            server_sha1: String::new(),
            java_major: 0,
        })
    }

    /// Constructs pins from a retrieved and verified Mojang version JSON document.
    pub fn from_version_json(
        version_id: &str,
        manifest_sha1: Option<&str>,
        manifest_url: Option<String>,
        version_json: &Value,
    ) -> Result<Self, String> {
        validate_version_id(version_id)?;
        let manifests = manifest_sha1
            .filter(|s| !s.is_empty())
            .map(|s| vec![s.to_ascii_lowercase()])
            .unwrap_or_default();
        let client_sha1 = version_json["downloads"]["client"]["sha1"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let server_sha1 = version_json["downloads"]["server"]["sha1"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let java_major = version_json["javaVersion"]["majorVersion"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(8);
        Ok(Self {
            version: version_id.to_owned(),
            manifests,
            manifest_url,
            client_sha1,
            server_sha1,
            java_major,
        })
    }

    /// Checks whether a version JSON SHA-1 matches the pinned list.
    /// When `manifests` is empty (e.g. a local/unpinned metadata file), returns false.
    pub fn accepts_manifest_sha1(&self, digest: &str) -> bool {
        self.manifests
            .iter()
            .any(|expected| expected.eq_ignore_ascii_case(digest))
    }

    /// URL to download the primary version JSON.
    pub fn primary_manifest_url(&self, sources: &MojangSources) -> String {
        if let Some(url) = &self.manifest_url {
            return url.clone();
        }
        let sha1 = self.manifests.first().map(String::as_str).unwrap_or("");
        sources.pinned_version_json_url(sha1, &self.version)
    }
}

/// Mojang release classification from `version_manifest_v2.json` (never mixing categories).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionKind {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
    Other(String),
}

impl VersionKind {
    /// Parses Mojang's `"type"` string without silently discarding unknown types.
    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "release" => Self::Release,
            "snapshot" => Self::Snapshot,
            "old_beta" => Self::OldBeta,
            "old_alpha" => Self::OldAlpha,
            other => Self::Other(other.to_owned()),
        }
    }

    /// Canonical Mojang `"type"` string.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Release => "release",
            Self::Snapshot => "snapshot",
            Self::OldBeta => "old_beta",
            Self::OldAlpha => "old_alpha",
            Self::Other(s) => s.as_str(),
        }
    }
}

/// Query filters for searching and browsing Mojang versions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VersionFilter {
    pub include_releases: bool,
    pub include_snapshots: bool,
    pub include_old_beta: bool,
    pub include_old_alpha: bool,
    pub query: Option<String>,
}

impl VersionFilter {
    /// Default filter showing stable releases only.
    pub fn releases_only() -> Self {
        Self {
            include_releases: true,
            ..Self::default()
        }
    }

    /// Filter including all official Mojang categories.
    pub fn all() -> Self {
        Self {
            include_releases: true,
            include_snapshots: true,
            include_old_beta: true,
            include_old_alpha: true,
            query: None,
        }
    }

    /// Evaluates whether `entry` matches this filter.
    pub fn matches(&self, entry: &ManifestVersion) -> bool {
        let kind_ok = match entry.version_kind() {
            VersionKind::Release => self.include_releases,
            VersionKind::Snapshot => self.include_snapshots,
            VersionKind::OldBeta => self.include_old_beta,
            VersionKind::OldAlpha => self.include_old_alpha,
            VersionKind::Other(_) => self.include_snapshots && self.include_old_alpha,
        };
        if !kind_ok {
            return false;
        }
        match self
            .query
            .as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
        {
            Some(q) => {
                let needle = q.to_ascii_lowercase();
                entry.id.to_ascii_lowercase().contains(&needle)
                    || entry.kind.to_ascii_lowercase().contains(&needle)
            }
            None => true,
        }
    }
}

/// Mojang `version_manifest_v2.json` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<ManifestVersion>,
}

/// Latest release/snapshot IDs from `version_manifest_v2.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

/// A single entry in Mojang's `version_manifest_v2.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestVersion {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    #[serde(default)]
    pub time: String,
    #[serde(default)]
    pub release_time: String,
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub compliance_level: Option<u32>,
}

impl ManifestVersion {
    /// Returns the typed version classification.
    pub fn version_kind(&self) -> VersionKind {
        VersionKind::parse(&self.kind)
    }
}

impl VersionManifest {
    /// Parses a `version_manifest_v2.json` payload, rejecting empty or structurally invalid lists.
    pub fn parse(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("Mojang version manifest response was empty".into());
        }
        let parsed: Self = serde_json::from_str(trimmed)
            .map_err(|e| format!("Invalid Mojang version manifest: {e}"))?;
        if parsed.versions.is_empty() {
            return Err("Mojang version manifest contains zero versions".into());
        }
        Ok(parsed)
    }

    /// Finds a version by exact ID.
    pub fn find(&self, id: &str) -> Option<&ManifestVersion> {
        self.versions.iter().find(|v| v.id == id)
    }

    /// Resolves `"latest"` / `"release"`, `"latest-snapshot"` / `"snapshot"`, or an exact version ID.
    pub fn resolve(&self, selector: &str) -> Result<&ManifestVersion, String> {
        let trimmed = selector.trim();
        if trimmed.is_empty() {
            return Err("Version selector cannot be empty".into());
        }
        let target_id = match trimmed {
            "latest" | "release" => {
                if self.latest.release.is_empty() {
                    return Err("Mojang version manifest does not specify latest.release".into());
                }
                self.latest.release.as_str()
            }
            "latest-snapshot" | "snapshot" => {
                if self.latest.snapshot.is_empty() {
                    return Err("Mojang version manifest does not specify latest.snapshot".into());
                }
                self.latest.snapshot.as_str()
            }
            id => {
                validate_version_id(id)?;
                id
            }
        };
        self.find(target_id).ok_or_else(|| {
            format!(
                "Minecraft version {selector:?} was not found in Mojang's manifest (latest release: {})",
                self.latest.release
            )
        })
    }

    /// Returns the latest stable release entry.
    pub fn latest_release(&self) -> Option<&ManifestVersion> {
        self.find(&self.latest.release).or_else(|| {
            self.versions
                .iter()
                .find(|v| v.version_kind() == VersionKind::Release)
        })
    }

    /// Returns the latest snapshot entry.
    pub fn latest_snapshot(&self) -> Option<&ManifestVersion> {
        self.find(&self.latest.snapshot).or_else(|| {
            self.versions
                .iter()
                .find(|v| v.version_kind() == VersionKind::Snapshot)
        })
    }

    /// Returns all entries matching `filter` in manifest order (newest first).
    pub fn filter(&self, filter: &VersionFilter) -> Vec<&ManifestVersion> {
        self.versions.iter().filter(|v| filter.matches(v)).collect()
    }

    /// Returns all historical releases (stable releases excluding `latest.release`).
    pub fn historical_releases(&self) -> Vec<&ManifestVersion> {
        self.versions
            .iter()
            .filter(|v| v.version_kind() == VersionKind::Release && v.id != self.latest.release)
            .collect()
    }
}

/// Converts a Maven coordinate (`group:artifact:version[:classifier][@ext]`) to a validated relative path.
pub fn maven_relative_path(coord: &str) -> Result<PathBuf, String> {
    let (base, ext) = coord.split_once('@').unwrap_or((coord, "jar"));
    let parts: Vec<&str> = base.split(':').collect();
    let (group, artifact, version, classifier) = match parts.as_slice() {
        [g, a, v] => (*g, *a, *v, None),
        [g, a, v, c] => (*g, *a, *v, Some(*c)),
        _ => {
            return Err(format!(
                "Invalid Maven coordinate in library metadata: {coord:?}"
            ));
        }
    };
    let safe_seg =
        |s: &str| !s.is_empty() && !s.contains('/') && !s.contains('\\') && !s.contains("..");
    if !safe_seg(group)
        || !safe_seg(artifact)
        || !safe_seg(version)
        || !safe_seg(ext)
        || classifier.is_some_and(|c| !safe_seg(c))
    {
        return Err(format!(
            "Unsafe Maven coordinate in library metadata: {coord:?}"
        ));
    }
    let suffix = classifier.map(|c| format!("-{c}")).unwrap_or_default();
    let rel = format!(
        "{}/{artifact}/{version}/{artifact}-{version}{suffix}.{ext}",
        group.replace('.', "/")
    );
    safe_relative_path(&rel)
}

/// Validates a Minecraft version identifier to prevent directory traversal.
pub fn validate_version_id(version: &str) -> Result<(), String> {
    if version.is_empty()
        || version == "."
        || version == ".."
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.- ".contains(&b))
    {
        return Err(format!("Unsafe Minecraft version identifier: {version:?}"));
    }
    Ok(())
}

/// Validates a relative resource/library path from metadata, rejecting traversal or backslashes.
pub fn safe_relative_path(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.contains('\\') || raw.starts_with('/') {
        return Err(format!("Unsafe relative path in metadata: {raw:?}"));
    }
    let path = Path::new(raw);
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("Path traversal rejected in metadata: {raw:?}"));
    }
    Ok(path.to_path_buf())
}

/// Returns true if `hash` is a 40-character hexadecimal SHA-1 string.
pub fn is_valid_sha1_hex(hash: &str) -> bool {
    hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Computes lowercase SHA-1 hex digest of a byte slice.
pub fn sha1_hex(data: &[u8]) -> String {
    Sha1::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Streams `path` and computes lowercase SHA-1 hex digest, returning `None` if unreadable.
pub fn sha1_file(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_research_lock_and_rejects_traversal() {
        let lock = r#"{
            "minecraft": {
                "version": "26.3",
                "manifest_sha1": "11f1aefe473eefba0af62e3286c33b692807b2eb",
                "accepted_manifest_sha1": ["4fe1aa1ef8da1cb95c5bad1fb98890ca56dd8ca3"],
                "client_sha1": "e877b6a07acd633fb3bb475002175cec036e7b87",
                "server_sha1": "33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c",
                "java_major": 25
            }
        }"#;
        let pins = VersionPins::from_lock_str(lock).unwrap();
        assert_eq!(pins.version, "26.3");
        assert_eq!(pins.manifests.len(), 2);
        assert!(pins.accepts_manifest_sha1("4FE1AA1EF8DA1CB95C5BAD1FB98890CA56DD8CA3"));
        assert_eq!(pins.java_major, 25);

        assert!(validate_version_id("../evil").is_err());
        assert!(safe_relative_path("com/mojang/test.jar").is_ok());
        assert!(safe_relative_path("com\\mojang\\test.jar").is_err());
        assert!(safe_relative_path("../secret").is_err());
    }

    #[test]
    fn parses_version_manifest_v2() {
        let body = r#"{
            "latest": {"release": "26.3", "snapshot": "26w14a"},
            "versions": [{
                "id": "26.3",
                "type": "release",
                "url": "https://piston-meta.mojang.com/v1/packages/abc/26.3.json",
                "time": "2026-01-01T00:00:00+00:00",
                "releaseTime": "2026-01-01T00:00:00+00:00",
                "sha1": "abc123"
            }]
        }"#;
        let manifest = VersionManifest::parse(body).unwrap();
        assert_eq!(manifest.latest.release, "26.3");
        let v = manifest.find("26.3").unwrap();
        let pins = VersionPins::from_manifest_entry(v).unwrap();
        assert_eq!(pins.manifests, vec!["abc123"]);
    }
}
