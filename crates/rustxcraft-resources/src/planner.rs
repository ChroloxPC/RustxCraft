//! Download plan construction from Mojang version JSON and asset indexes.

use crate::pins::{MojangSources, VersionPins, is_valid_sha1_hex, safe_relative_path};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Target operating system & CPU architecture used to evaluate Mojang library rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetPlatform {
    /// Mojang `os.name`: `"windows"`, `"linux"`, or `"osx"`.
    pub os_name: String,
    /// Architecture aliases matched against Mojang `os.arch` and `${arch}` native classifiers.
    pub arch_aliases: Vec<String>,
    /// Pointer width string (`"64"` or `"32"`) for `${arch}` substitution.
    pub word_bits: &'static str,
}

impl TargetPlatform {
    /// Returns the platform matching the current compilation target.
    pub fn current() -> Self {
        let os_name = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "osx"
        } else {
            "linux"
        };
        let (arch_aliases, word_bits) = match std::env::consts::ARCH {
            "x86_64" => (vec!["x86_64", "amd64", "x64"], "64"),
            "aarch64" => (vec!["arm64", "aarch64"], "64"),
            "x86" => (vec!["x86", "i686"], "32"),
            other => (
                vec![other],
                if cfg!(target_pointer_width = "64") {
                    "64"
                } else {
                    "32"
                },
            ),
        };
        Self {
            os_name: os_name.to_owned(),
            arch_aliases: arch_aliases.into_iter().map(str::to_owned).collect(),
            word_bits,
        }
    }

    /// Explicit Windows x86_64 target for planning Windows installations from any host.
    pub fn windows_x64() -> Self {
        Self {
            os_name: "windows".to_owned(),
            arch_aliases: vec!["x86_64".into(), "amd64".into(), "x64".into()],
            word_bits: "64",
        }
    }

    /// Explicit Windows ARM64 target.
    pub fn windows_arm64() -> Self {
        Self {
            os_name: "windows".to_owned(),
            arch_aliases: vec!["arm64".into(), "aarch64".into()],
            word_bits: "64",
        }
    }
}

/// Options controlling which optional resource groups to include in the download plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WantedResources {
    pub server_jar: bool,
    pub libraries: bool,
    pub logging: bool,
    pub assets: bool,
}

impl Default for WantedResources {
    fn default() -> Self {
        Self {
            server_jar: true,
            libraries: true,
            logging: true,
            assets: true,
        }
    }
}

/// A single verified artifact to fetch and store locally.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadItem {
    pub url: String,
    pub path: PathBuf,
    pub sha1: String,
    pub size: Option<u64>,
    pub label: String,
}

/// Resolved file locations and download queue produced from a verified version JSON.
#[derive(Clone, Debug)]
pub struct ResourcePlan {
    pub version: String,
    pub version_json_path: PathBuf,
    pub client_jar_path: PathBuf,
    pub server_jar_path: Option<PathBuf>,
    pub asset_index_path: Option<PathBuf>,
    pub asset_index_url: Option<String>,
    pub asset_index_sha1: Option<String>,
    pub asset_index_size: Option<u64>,
    pub items: Vec<DownloadItem>,
}

impl ResourcePlan {
    /// Builds the pre-asset-index download plan from a verified version JSON document.
    pub fn from_version_json(
        pins: &VersionPins,
        version_json: &Value,
        root: &Path,
        platform: &TargetPlatform,
        wanted: WantedResources,
    ) -> Result<Self, String> {
        let v = &pins.version;
        let versions_dir = root.join("versions").join(v);
        let version_json_path = versions_dir.join(format!("{v}.json"));
        let client_jar_path = versions_dir.join(format!("{v}.jar"));

        let mut items = Vec::new();
        items.push(resolve_jar(
            version_json,
            "client",
            &pins.client_sha1,
            client_jar_path.clone(),
            v,
        )?);

        let server_jar_path = if wanted.server_jar {
            let server_path = versions_dir.join(format!("{v}-server.jar"));
            items.push(resolve_jar(
                version_json,
                "server",
                &pins.server_sha1,
                server_path.clone(),
                v,
            )?);
            Some(server_path)
        } else {
            None
        };

        if wanted.libraries {
            let libs = version_json["libraries"]
                .as_array()
                .ok_or_else(|| format!("Version {v} JSON is missing 'libraries' array"))?;
            for library in libs {
                if !library_applies(library, platform) {
                    continue;
                }
                if let Some(artifact) = non_null(&library["downloads"]["artifact"]) {
                    items.push(library_item(artifact, root)?);
                }
                if let Some(classifier_key) = native_classifier(library, platform)
                    && let Some(native) =
                        non_null(&library["downloads"]["classifiers"][classifier_key.as_str()])
                {
                    items.push(library_item(native, root)?);
                }
            }
        }

        if wanted.logging
            && let Some(logging) = non_null(&version_json["logging"]["client"]["file"])
        {
            let id = str_field(logging, "id", "logging.client.file")?;
            items.push(DownloadItem {
                url: str_field(logging, "url", "logging.client.file")?.to_owned(),
                path: root
                    .join("assets/log_configs")
                    .join(safe_relative_path(id)?),
                sha1: str_field(logging, "sha1", "logging.client.file")?.to_ascii_lowercase(),
                size: logging["size"].as_u64(),
                label: format!("log config {id}"),
            });
        }

        let (asset_index_path, asset_index_url, asset_index_sha1, asset_index_size) =
            if wanted.assets {
                let index = non_null(&version_json["assetIndex"])
                    .ok_or_else(|| format!("Version {v} JSON is missing 'assetIndex'"))?;
                let id = str_field(index, "id", "assetIndex")?;
                let url = str_field(index, "url", "assetIndex")?.to_owned();
                let sha1 = str_field(index, "sha1", "assetIndex")?.to_ascii_lowercase();
                let path = root
                    .join("assets/indexes")
                    .join(safe_relative_path(&format!("{id}.json"))?);
                (Some(path), Some(url), Some(sha1), index["size"].as_u64())
            } else {
                (None, None, None, None)
            };

        dedup_items(&mut items);

        Ok(Self {
            version: v.clone(),
            version_json_path,
            client_jar_path,
            server_jar_path,
            asset_index_path,
            asset_index_url,
            asset_index_sha1,
            asset_index_size,
            items,
        })
    }

    /// Parses a verified asset index JSON and appends deduplicated asset objects to the plan.
    pub fn append_asset_index(
        &mut self,
        asset_index_json: &Value,
        root: &Path,
        sources: &MojangSources,
    ) -> Result<usize, String> {
        let objects = asset_index_json["objects"]
            .as_object()
            .ok_or("Asset index JSON is missing 'objects' map")?;
        let before = self.items.len();
        for (name, entry) in objects {
            let Some(hash) = entry["hash"].as_str() else {
                continue;
            };
            if !is_valid_sha1_hex(hash) {
                continue;
            }
            let lower = hash.to_ascii_lowercase();
            self.items.push(DownloadItem {
                url: sources.asset_object_url(&lower),
                path: root.join("assets/objects").join(&lower[..2]).join(&lower),
                sha1: lower,
                size: entry["size"].as_u64(),
                label: name.clone(),
            });
        }
        dedup_items(&mut self.items);
        Ok(self.items.len() - before)
    }
}

fn non_null(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}

fn str_field<'a>(obj: &'a Value, key: &str, context: &str) -> Result<&'a str, String> {
    obj.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Missing '{key}' in {context}"))
}

fn resolve_jar(
    version_json: &Value,
    key: &str,
    pinned_sha1: &str,
    path: PathBuf,
    version: &str,
) -> Result<DownloadItem, String> {
    let dl = non_null(&version_json["downloads"][key])
        .ok_or_else(|| format!("Version {version} JSON lists no '{key}' download"))?;
    let url = str_field(dl, "url", &format!("downloads.{key}"))?.to_owned();
    let sha1 = str_field(dl, "sha1", &format!("downloads.{key}"))?.to_ascii_lowercase();
    if !pinned_sha1.is_empty() && !sha1.eq_ignore_ascii_case(pinned_sha1) {
        return Err(format!(
            "Version {version} '{key}' SHA-1 ({sha1}) does not match pinned SHA-1 ({pinned_sha1})"
        ));
    }
    Ok(DownloadItem {
        url,
        path,
        sha1,
        size: dl["size"].as_u64(),
        label: format!("{version} {key}.jar"),
    })
}

fn library_item(artifact: &Value, root: &Path) -> Result<DownloadItem, String> {
    let rel = str_field(artifact, "path", "library artifact")?;
    let path = root.join("libraries").join(safe_relative_path(rel)?);
    Ok(DownloadItem {
        url: str_field(artifact, "url", "library artifact")?.to_owned(),
        path,
        sha1: str_field(artifact, "sha1", "library artifact")?.to_ascii_lowercase(),
        size: artifact["size"].as_u64(),
        label: rel.to_owned(),
    })
}

fn dedup_items(items: &mut Vec<DownloadItem>) {
    let mut seen = HashSet::with_capacity(items.len());
    items.retain(|item| seen.insert(item.path.clone()));
}

/// Evaluates Mojang's `rules` array for `platform`: the last matching rule decides; no rules = allow.
pub fn library_applies(library: &Value, platform: &TargetPlatform) -> bool {
    let Some(rules) = library["rules"].as_array() else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        let os_ok = rule["os"]["name"]
            .as_str()
            .is_none_or(|name| name == platform.os_name);
        let arch_ok = rule["os"]["arch"]
            .as_str()
            .is_none_or(|arch| platform.arch_aliases.iter().any(|a| a == arch));
        if os_ok && arch_ok {
            allowed = rule["action"].as_str() == Some("allow");
        }
    }
    allowed
}

/// Returns the native classifier key for `platform`, expanding `${arch}` if present.
pub fn native_classifier(library: &Value, platform: &TargetPlatform) -> Option<String> {
    library["natives"][platform.os_name.as_str()]
        .as_str()
        .map(|key| key.replace("${arch}", platform.word_bits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_windows_plan_with_client_server_natives_and_deduped_assets() {
        let pins = VersionPins {
            version: "26.3".into(),
            manifests: vec!["a".repeat(40)],
            manifest_url: None,
            client_sha1: "b".repeat(40),
            server_sha1: "c".repeat(40),
            java_major: 25,
        };
        let version_json = json!({
            "downloads": {
                "client": {"url": "https://example.invalid/client.jar", "sha1": "b".repeat(40), "size": 100},
                "server": {"url": "https://example.invalid/server.jar", "sha1": "c".repeat(40), "size": 200}
            },
            "libraries": [
                {
                    "name": "org.lwjgl:lwjgl:3.3.3",
                    "downloads": {
                        "artifact": {"path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar", "url": "https://example.invalid/lwjgl.jar", "sha1": "d".repeat(40), "size": 50},
                        "classifiers": {
                            "natives-windows": {"path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar", "url": "https://example.invalid/lwjgl-win.jar", "sha1": "e".repeat(40), "size": 60}
                        }
                    },
                    "natives": {"windows": "natives-windows", "linux": "natives-linux"},
                    "rules": [{"action": "allow", "os": {"name": "windows"}}]
                },
                {
                    "name": "ca.weblite:java-objc-bridge:1.1",
                    "downloads": {
                        "artifact": {"path": "ca/weblite/objc.jar", "url": "https://example.invalid/objc.jar", "sha1": "f".repeat(40), "size": 10}
                    },
                    "rules": [{"action": "allow", "os": {"name": "osx"}}]
                }
            ],
            "logging": {
                "client": {
                    "file": {"id": "client-1.12.xml", "url": "https://example.invalid/log.xml", "sha1": "1".repeat(40), "size": 25}
                }
            },
            "assetIndex": {"id": "34", "url": "https://example.invalid/34.json", "sha1": "2".repeat(40), "size": 30}
        });

        let root = Path::new("/tmp/rustxcraft-test-mc");
        let mut plan = ResourcePlan::from_version_json(
            &pins,
            &version_json,
            root,
            &TargetPlatform::windows_x64(),
            WantedResources::default(),
        )
        .unwrap();
        // client + server + lwjgl artifact + lwjgl windows native + log config = 5 items (osx omitted)
        assert_eq!(plan.items.len(), 5);
        assert!(
            plan.items
                .iter()
                .any(|i| i.path.ends_with("26.3-server.jar"))
        );
        assert!(
            plan.items
                .iter()
                .any(|i| i.path.ends_with("lwjgl-3.3.3-natives-windows.jar"))
        );

        let asset_hash = "0123456789abcdef0123456789abcdef01234567";
        let index_json = json!({
            "objects": {
                "minecraft/sounds/a.ogg": {"hash": asset_hash, "size": 12},
                "minecraft/sounds/b.ogg": {"hash": asset_hash, "size": 12}
            }
        });
        let added = plan
            .append_asset_index(&index_json, root, &MojangSources::live())
            .unwrap();
        assert_eq!(added, 1);
        assert_eq!(plan.items.len(), 6);
    }

    #[test]
    fn rejects_mismatched_pinned_sha1() {
        let pins = VersionPins {
            version: "26.3".into(),
            manifests: vec!["a".repeat(40)],
            manifest_url: None,
            client_sha1: "b".repeat(40),
            server_sha1: "c".repeat(40),
            java_major: 25,
        };
        let bad = json!({
            "downloads": {
                "client": {"url": "https://example.invalid/client.jar", "sha1": "0".repeat(40), "size": 100}
            },
            "libraries": []
        });
        assert!(
            ResourcePlan::from_version_json(
                &pins,
                &bad,
                Path::new("/tmp/x"),
                &TargetPlatform::windows_x64(),
                WantedResources::default(),
            )
            .is_err()
        );
    }
}
