//! Reliable Mojang Minecraft version installation coordinator and native-engine
//! compatibility classifier.

use crate::downloader::{DownloadConfig, DownloadProgress, Downloader, write_atomic};
use crate::java_bootstrap::{
    MOJANG_JAVA_RUNTIMES_URL, detect_available_javas, download_mojang_runtime, mojang_java_platform,
};
use crate::pins::{MojangSources, VersionKind, VersionPins, sha1_file, sha1_hex};
use crate::planner::{ResourcePlan, TargetPlatform, WantedResources, extract_natives};
use crate::versions::{
    DEFAULT_MANIFEST_TTL_SECS, InstallState, InstallStateRecord, JavaRequirement, ManifestCache,
    VersionMetadata, inspect_version_disk, unix_now, write_install_state,
};
use crate::windows_paths::RustxCraftPaths;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Separates Mojang distribution support from RustxCraft's native Rust engine compatibility.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineCompatibility {
    pub version: String,
    pub downloadable: bool,
    pub installable: bool,
    pub java_launchable: bool,
    pub native_engine_supported: bool,
    pub native_target_version: Option<String>,
    pub reason: String,
}

/// Classifies what a Minecraft version supports in RustxCraft without conflating Mojang
/// launcher downloads with RustxCraft's native engine protocol/registry target.
pub fn classify_engine_compatibility(
    repo_root: Option<&Path>,
    version: &str,
    metadata: Option<&VersionMetadata>,
    installed_on_disk: bool,
) -> EngineCompatibility {
    let lock_version = repo_root
        .and_then(|root| VersionPins::from_lock_dir(root).ok())
        .map(|pins| pins.version);

    let has_client_dl = metadata.is_some_and(|m| m.downloads.client.is_some());
    let has_main_class = metadata.is_some_and(|m| !m.main_class.is_empty());
    let is_obfuscated = metadata.is_some_and(VersionMetadata::has_obfuscation_mappings);

    let native_engine_supported = match lock_version.as_deref() {
        Some(pinned) if pinned == version => !is_obfuscated,
        _ => false,
    };

    let reason = if native_engine_supported {
        format!(
            "Minecraft {version} matches RustxCraft's native engine target ({version}) and is also Java-launchable."
        )
    } else if let Some(pinned) = lock_version.as_deref() {
        format!(
            "Minecraft {version} is downloadable/installable via Mojang and launchable as Java Edition, \
             but RustxCraft's native Rust engine targets pinned release {pinned} (schema/protocol/registries differ)."
        )
    } else {
        format!(
            "Minecraft {version} is downloadable/installable via Mojang and launchable as Java Edition; \
             native engine target verification requires repository research-lock.json."
        )
    };

    EngineCompatibility {
        version: version.to_owned(),
        downloadable: true,
        installable: metadata.is_none() || has_client_dl,
        java_launchable: installed_on_disk || (has_client_dl && has_main_class),
        native_engine_supported,
        native_target_version: lock_version,
        reason,
    }
}

/// Options controlling [`install_version`].
#[derive(Clone, Debug)]
pub struct InstallOptions {
    /// Version selector: `"latest"`, `"latest-snapshot"`, or an exact version ID (e.g. `"26.4.1"`).
    pub selector: String,
    pub concurrency: usize,
    pub force: bool,
    pub refresh_manifest: bool,
    pub install_java: bool,
    pub include_server_jar: bool,
    pub platform: TargetPlatform,
    pub repo_root: Option<PathBuf>,
}

impl InstallOptions {
    /// Default installation options for `selector` on the current platform.
    pub fn new(selector: impl Into<String>) -> Self {
        Self {
            selector: selector.into(),
            concurrency: crate::downloader::DEFAULT_CONCURRENCY,
            force: false,
            refresh_manifest: false,
            install_java: true,
            include_server_jar: false,
            platform: TargetPlatform::current(),
            repo_root: None,
        }
    }
}

/// Summary of a completed, SHA-1-verified Minecraft installation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallSummary {
    pub version: String,
    pub kind: VersionKind,
    pub minecraft_dir: PathBuf,
    pub version_json: PathBuf,
    pub client_jar: PathBuf,
    pub natives_dir: PathBuf,
    pub files_verified: usize,
    pub bytes_fetched: u64,
    pub natives_extracted: usize,
    pub java_requirement: JavaRequirement,
    pub java_home: Option<PathBuf>,
    pub compatibility: EngineCompatibility,
    pub already_installed: bool,
}

/// Executes the full dynamic Mojang installation pipeline for any version in `version_manifest_v2.json`.
pub fn install_version(
    options: &InstallOptions,
    paths: &RustxCraftPaths,
    sources: &MojangSources,
    cancel: &AtomicBool,
    progress: &(dyn Fn(DownloadProgress) + Sync),
    log: &dyn Fn(&str),
) -> Result<InstallSummary, String> {
    let downloader = Downloader::new(DownloadConfig {
        concurrency: options.concurrency.max(1),
        ..DownloadConfig::default()
    });

    log(&format!(
        "Resolving Minecraft version {:?} from Mojang manifest {}",
        options.selector, sources.version_manifest_url
    ));
    let manifest_cache = ManifestCache::in_cache_dir(&paths.cache_dir);
    let loaded = manifest_cache.load(
        sources,
        &downloader,
        options.refresh_manifest,
        DEFAULT_MANIFEST_TTL_SECS,
        cancel,
    )?;
    if let Some(err) = &loaded.refresh_error {
        log(&format!(
            "Warning: Mojang manifest refresh failed ({err}); using cached manifest"
        ));
    }

    let entry = loaded.manifest.resolve(&options.selector)?.clone();
    let version = entry.id.clone();
    let kind = entry.version_kind();
    let vdir = paths.minecraft_dir.join("versions").join(&version);
    let json_path = vdir.join(format!("{version}.json"));
    let natives_dir = paths.minecraft_dir.join("natives").join(&version);

    let wanted = WantedResources {
        server_jar: options.include_server_jar,
        libraries: true,
        logging: true,
        assets: true,
    };

    if !options.force {
        let disk = inspect_version_disk(&paths.minecraft_dir, &version, &options.platform, wanted);
        if disk.state == InstallState::Installed
            && let Ok(meta) = VersionMetadata::from_file(&json_path, Some(&version))
        {
            let java_req = meta.java_requirement();
            let java_home = find_matching_java(paths, &java_req);
            let compat = classify_engine_compatibility(
                options.repo_root.as_deref(),
                &version,
                Some(&meta),
                true,
            );
            return Ok(InstallSummary {
                version,
                kind,
                minecraft_dir: paths.minecraft_dir.clone(),
                version_json: json_path,
                client_jar: vdir.join(format!("{}.jar", entry.id)),
                natives_dir,
                files_verified: 0,
                bytes_fetched: 0,
                natives_extracted: 0,
                java_requirement: java_req,
                java_home,
                compatibility: compat,
                already_installed: true,
            });
        }
    }

    fs::create_dir_all(&vdir).map_err(|e| format!("{}: {e}", vdir.display()))?;
    write_install_state(
        &paths.minecraft_dir,
        &InstallStateRecord {
            version: version.clone(),
            state: InstallState::Installing,
            manifest_sha1: (!entry.sha1.is_empty()).then(|| entry.sha1.clone()),
            java_major: None,
            files_verified: 0,
            last_error: None,
            updated_at_unix: unix_now(),
        },
    )?;

    let install_result = (|| -> Result<InstallSummary, String> {
        let version_bytes = ensure_version_metadata_bytes(
            &downloader,
            &entry.url,
            &entry.sha1,
            &json_path,
            &version,
            cancel,
        )?;
        let meta = VersionMetadata::parse(&version_bytes, Some(&version))?;
        let java_req = meta.java_requirement();
        log(&format!(
            "Minecraft {version} ({}) requires Java {} ({})",
            kind.as_str(),
            java_req.major_version,
            java_req.component
        ));

        let pins = VersionPins::from_version_json(
            &version,
            (!entry.sha1.is_empty()).then_some(entry.sha1.as_str()),
            Some(entry.url.clone()),
            &meta.raw,
        )?;

        let mut plan = ResourcePlan::from_version_json_with_sources(
            &pins,
            &meta.raw,
            &paths.minecraft_dir,
            &options.platform,
            wanted,
            sources,
        )?;

        if let (Some(idx_path), Some(idx_url), Some(idx_sha1)) = (
            plan.asset_index_path.clone(),
            plan.asset_index_url.clone(),
            plan.asset_index_sha1.clone(),
        ) {
            let idx_bytes = ensure_version_metadata_bytes(
                &downloader,
                &idx_url,
                &idx_sha1,
                &idx_path,
                &format!("{version} asset index"),
                cancel,
            )?;
            let idx_json: Value = serde_json::from_slice(&idx_bytes)
                .map_err(|e| format!("Invalid asset index JSON for {version}: {e}"))?;
            plan.append_asset_index(&idx_json, &paths.minecraft_dir, sources)?;
        }

        let files_verified = plan.items.len();
        log(&format!(
            "Verifying and downloading {files_verified} resource file(s) for Minecraft {version}"
        ));
        let bytes_fetched = downloader.fetch_items(plan.items, cancel, progress)?;

        let natives_extracted = extract_natives(
            &meta.raw,
            &paths.minecraft_dir,
            &options.platform,
            &natives_dir,
        )?;

        let java_home = resolve_or_install_java(
            options.install_java,
            &java_req,
            paths,
            &downloader,
            cancel,
            progress,
            log,
        )?;

        let verified =
            inspect_version_disk(&paths.minecraft_dir, &version, &options.platform, wanted);
        if !verified.issues.is_empty() {
            return Err(format!(
                "Post-install verification failed for Minecraft {version}: {}",
                verified.issues.join("; ")
            ));
        }

        write_install_state(
            &paths.minecraft_dir,
            &InstallStateRecord {
                version: version.clone(),
                state: InstallState::Installed,
                manifest_sha1: (!entry.sha1.is_empty()).then(|| entry.sha1.clone()),
                java_major: Some(java_req.major_version),
                files_verified,
                last_error: None,
                updated_at_unix: unix_now(),
            },
        )?;

        let compat = classify_engine_compatibility(
            options.repo_root.as_deref(),
            &version,
            Some(&meta),
            true,
        );

        Ok(InstallSummary {
            version: version.clone(),
            kind,
            minecraft_dir: paths.minecraft_dir.clone(),
            version_json: plan.version_json_path,
            client_jar: plan.client_jar_path,
            natives_dir,
            files_verified,
            bytes_fetched,
            natives_extracted,
            java_requirement: java_req,
            java_home,
            compatibility: compat,
            already_installed: false,
        })
    })();

    match install_result {
        Ok(summary) => Ok(summary),
        Err(err) => {
            let state = if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                InstallState::Incomplete
            } else {
                InstallState::Failed
            };
            let _ = write_install_state(
                &paths.minecraft_dir,
                &InstallStateRecord {
                    version: version.clone(),
                    state,
                    manifest_sha1: (!entry.sha1.is_empty()).then(|| entry.sha1.clone()),
                    java_major: None,
                    files_verified: 0,
                    last_error: Some(err.clone()),
                    updated_at_unix: unix_now(),
                },
            );
            Err(err)
        }
    }
}

fn ensure_version_metadata_bytes(
    downloader: &Downloader,
    url: &str,
    expected_sha1: &str,
    dest: &Path,
    label: &str,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    if !expected_sha1.is_empty()
        && sha1_file(dest).is_some_and(|h| h.eq_ignore_ascii_case(expected_sha1))
        && let Ok(bytes) = fs::read(dest)
        && !bytes.is_empty()
    {
        return Ok(bytes);
    }
    let bytes = if expected_sha1.is_empty() {
        downloader.fetch_metadata_checked(url, label, cancel)?
    } else {
        downloader.fetch_json_verified(
            url,
            |actual| actual.eq_ignore_ascii_case(expected_sha1),
            label,
            cancel,
        )?
    };
    write_atomic(dest, &bytes)?;
    Ok(bytes)
}

fn find_matching_java(paths: &RustxCraftPaths, req: &JavaRequirement) -> Option<PathBuf> {
    let runtime_root = paths.minecraft_dir.join("runtime");
    let extra = rustxcraft_prepare::java::minecraft_runtimes(&runtime_root);
    detect_available_javas(paths, &extra)
        .into_iter()
        .find(|j| j.major == req.major_version)
        .map(|j| j.home)
}

fn resolve_or_install_java(
    install_java: bool,
    req: &JavaRequirement,
    paths: &RustxCraftPaths,
    downloader: &Downloader,
    cancel: &AtomicBool,
    progress: &(dyn Fn(DownloadProgress) + Sync),
    log: &dyn Fn(&str),
) -> Result<Option<PathBuf>, String> {
    if let Some(home) = find_matching_java(paths, req) {
        return Ok(Some(home));
    }
    if !install_java {
        log(&format!(
            "Java {} not installed locally (skipped runtime download by request)",
            req.major_version
        ));
        return Ok(None);
    }
    let Some(platform) = mojang_java_platform() else {
        log(&format!(
            "Warning: Mojang does not publish prebuilt Java runtimes for {}/{}; install Java {} manually to launch",
            std::env::consts::OS,
            std::env::consts::ARCH,
            req.major_version
        ));
        return Ok(None);
    };
    let runtime_root = paths.minecraft_dir.join("runtime");
    let home = download_mojang_runtime(
        MOJANG_JAVA_RUNTIMES_URL,
        &req.component,
        platform,
        &runtime_root,
        downloader,
        cancel,
        progress,
    )?;
    let _ = sha1_hex(&[]);
    Ok(Some(home))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn separates_native_engine_compatibility_from_downloadable_versions() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("research-lock.json"),
            r#"{"minecraft":{"version":"26.3","manifest_sha1":"a","client_sha1":"b","server_sha1":"c","java_major":25}}"#,
        )
        .unwrap();

        let compat_26_4_1 = classify_engine_compatibility(Some(dir.path()), "26.4.1", None, false);
        assert!(compat_26_4_1.downloadable);
        assert!(compat_26_4_1.installable);
        assert!(!compat_26_4_1.native_engine_supported);
        assert_eq!(compat_26_4_1.native_target_version.as_deref(), Some("26.3"));

        let compat_26_3 = classify_engine_compatibility(Some(dir.path()), "26.3", None, true);
        assert!(compat_26_3.native_engine_supported);
        assert!(compat_26_3.java_launchable);
    }
}
