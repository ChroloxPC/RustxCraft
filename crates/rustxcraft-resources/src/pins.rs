//! Mojang version manifests, `research-lock.json` pins, and safe relative path validation.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// Official Mojang Piston Meta base URL.
pub const PISTON_META_BASE: &str = "https://piston-meta.mojang.com";
/// Official Mojang version manifest v2 URL.
pub const VERSION_MANIFEST_V2_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
/// Official Mojang asset objects base URL.
pub const RESOURCES_BASE: &str = "https://resources.download.minecraft.net";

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
    pub fn from_manifest_entry(entry: &ManifestVersion) -> Result<Self, String> {
        validate_version_id(&entry.id)?;
        Ok(Self {
            version: entry.id.clone(),
            manifests: vec![entry.sha1.to_ascii_lowercase()],
            manifest_url: Some(entry.url.clone()),
            client_sha1: String::new(),
            server_sha1: String::new(),
            java_major: 25,
        })
    }

    /// Checks whether a version JSON SHA-1 matches the pinned list.
    pub fn accepts_manifest_sha1(&self, digest: &str) -> bool {
        self.manifests
            .iter()
            .any(|expected| expected.eq_ignore_ascii_case(digest))
    }

    /// URL to download the primary version JSON.
    pub fn primary_manifest_url(&self, sources: &MojangSources) -> String {
        self.manifest_url
            .clone()
            .unwrap_or_else(|| sources.pinned_version_json_url(&self.manifests[0], &self.version))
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
    pub time: String,
    pub release_time: String,
    pub sha1: String,
}

impl VersionManifest {
    /// Parses a `version_manifest_v2.json` payload.
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("Invalid Mojang version manifest: {e}"))
    }

    /// Finds a version by exact ID.
    pub fn find(&self, id: &str) -> Option<&ManifestVersion> {
        self.versions.iter().find(|v| v.id == id)
    }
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
