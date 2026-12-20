//! RustxCraft Resource Manager: official Mojang bootstrap, Windows paths, temporary Java
//! runtime management, `rustxcraft-prepare` execution, atomic activation, and `.starling` import.

pub mod activation;
pub mod downloader;
pub mod importer;
pub mod installer;
pub mod java_bootstrap;
pub mod pins;
pub mod planner;
pub mod versions;
pub mod windows_paths;

pub use activation::{activate_resources, has_prepared_manifest, prune_raw_downloads};
pub use downloader::{DownloadConfig, DownloadProgress, DownloadedGameFiles, Downloader};
pub use importer::{
    ArchiveClassification, ArchiveKind, ImportResult, classify_archive, install_archive,
};
pub use installer::{
    EngineCompatibility, InstallOptions, InstallSummary, classify_engine_compatibility,
    install_version,
};
pub use java_bootstrap::{
    DiscoveredJava, ResolvedJava, cleanup_temporary_java, detect_available_javas,
    inspect_java_home, resolve_java_runtime,
};
pub use pins::{
    LIBRARIES_BASE, LatestVersions, ManifestVersion, MojangSources, PISTON_DATA_BASE,
    PISTON_META_BASE, RESOURCES_BASE, VERSION_MANIFEST_V2_URL, VersionFilter, VersionKind,
    VersionManifest, VersionPins, maven_relative_path,
};
pub use planner::{
    DownloadItem, ResourcePlan, TargetPlatform, WantedResources, extract_natives, resolve_classpath,
};
pub use versions::{
    AssetIndexRef, CatalogEntry, DEFAULT_MANIFEST_TTL_SECS, DownloadDescriptor, InstallState,
    InstallStateRecord, JavaRequirement, JavaVersionSpec, ManifestCache, ManifestLoadResult,
    ManifestSource, VersionArguments, VersionDiskStatus, VersionDownloads, VersionMetadata,
    build_catalog, inspect_version_disk, read_install_state, scan_local_versions,
    write_install_state,
};
pub use windows_paths::RustxCraftPaths;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Options controlling a full end-to-end RustxCraft game resource bootstrap.
#[derive(Clone, Debug)]
pub struct BootstrapOptions {
    /// Repository/release root holding `research-lock.json` and exporter sources/bundles.
    pub repo_root: PathBuf,
    /// Optional explicit resource output directory (defaults to `<paths.version_resources(v)>`).
    pub output_dir: Option<PathBuf>,
    /// Whether to remove temporary Mojang Java runtimes downloaded specifically for preparation.
    pub cleanup_temp_java: bool,
    /// Whether to prune raw downloaded Mojang files (`versions/`, `libraries/`, `assets/`) after
    /// prepared resources pass `rustxcraft-prepare::check`.
    pub prune_raw_after_prepare: bool,
    /// Optional concurrency override for downloads.
    pub concurrency: usize,
    /// Re-run download/prepare even if target already passes `rustxcraft-prepare::check`.
    pub force: bool,
}

impl BootstrapOptions {
    /// Creates default bootstrap options anchored at `repo_root`.
    pub fn for_root(repo_root: PathBuf) -> Self {
        Self {
            repo_root,
            output_dir: None,
            cleanup_temp_java: true,
            prune_raw_after_prepare: false,
            concurrency: downloader::DEFAULT_CONCURRENCY,
            force: false,
        }
    }
}

/// Summary returned by [`bootstrap_and_prepare`].
#[derive(Clone, Debug)]
pub struct BootstrapSummary {
    pub version: String,
    pub resources_dir: PathBuf,
    pub files_verified: usize,
    pub bytes_fetched: u64,
    pub java_source: String,
    pub pruned_raw_cache: bool,
    pub already_prepared: bool,
}

/// Executes the complete Windows-ready official resource pipeline:
/// 1. Reads `research-lock.json` pins.
/// 2. Short-circuits if `target` already passes `rustxcraft_prepare::check` (unless `force` is set).
/// 3. Downloads & verifies client JAR, server JAR, libraries/natives, log config, asset index, and assets.
/// 4. Resolves Java 25 (or temporarily downloads Mojang's runtime).
/// 5. Runs `rustxcraft_prepare::prepare` + `rustxcraft_prepare::sounds` into staging.
/// 6. Verifies completeness via `rustxcraft_prepare::check` and atomically activates the resources.
/// 7. Cleans up temporary Java (and optionally raw Mojang downloads).
pub fn bootstrap_and_prepare(
    options: &BootstrapOptions,
    paths: &RustxCraftPaths,
    cancel: &AtomicBool,
    progress: &(dyn Fn(DownloadProgress) + Sync),
    log: &dyn Fn(&str),
) -> Result<BootstrapSummary, String> {
    let pins = VersionPins::from_lock_dir(&options.repo_root)?;
    let target = options
        .output_dir
        .clone()
        .unwrap_or_else(|| paths.version_resources(&pins.version));
    if !options.force
        && rustxcraft_prepare::check(&options.repo_root, &target).is_ok_and(|gaps| gaps.is_empty())
    {
        log(&format!(
            "Prepared resources already complete at {}",
            target.display()
        ));
        return Ok(BootstrapSummary {
            version: pins.version,
            resources_dir: target,
            files_verified: 0,
            bytes_fetched: 0,
            java_source: "cached (skipped)".into(),
            pruned_raw_cache: false,
            already_prepared: true,
        });
    }
    let downloader = Downloader::new(DownloadConfig {
        concurrency: options.concurrency.max(1),
        ..DownloadConfig::default()
    });

    log(&format!(
        "Bootstrapping Minecraft {} from Mojang",
        pins.version
    ));
    let downloaded = downloader.download_minecraft(
        &MojangSources::live(),
        &pins,
        &paths.minecraft_dir,
        &TargetPlatform::current(),
        WantedResources::default(),
        cancel,
        progress,
    )?;

    let version_json_bytes = fs::read(&downloaded.version_json)
        .map_err(|e| format!("{}: {e}", downloaded.version_json.display()))?;
    let version_json: serde_json::Value = serde_json::from_slice(&version_json_bytes)
        .map_err(|e| format!("Invalid {}: {e}", downloaded.version_json.display()))?;
    let java_component = version_json["javaVersion"]["component"].as_str();

    let needs_compiler = !rustxcraft_prepare::exporters::available(&options.repo_root);
    let resolved_java = resolve_java_runtime(
        i64::from(pins.java_major),
        needs_compiler,
        java_component,
        paths,
        &downloader,
        cancel,
        progress,
    )?;
    log(&format!(
        "Using Java {} ({})",
        pins.java_major, resolved_java.source_label
    ));

    let staging_output = paths.staging_dir.join(format!("prepared-{}", pins.version));
    if staging_output.exists() {
        let _ = fs::remove_dir_all(&staging_output);
    }
    fs::create_dir_all(&staging_output)
        .map_err(|e| format!("{}: {e}", staging_output.display()))?;

    let prep_result = (|| -> Result<(), String> {
        let prep_opts = rustxcraft_prepare::Options {
            root: options.repo_root.clone(),
            import: true,
            minecraft_dir: Some(paths.minecraft_dir.clone()),
            server_jar: downloaded.server_jar.clone(),
            java_home: Some(resolved_java.home.clone()),
            inputs: Default::default(),
            output: Some(staging_output.clone()),
        };
        let made = rustxcraft_prepare::prepare(&prep_opts, log)?;
        let _ = rustxcraft_prepare::add_assets(
            "sounds",
            &options.repo_root,
            Some(&made),
            Some(&paths.minecraft_dir),
            &Default::default(),
            log,
        )?;
        let gaps = rustxcraft_prepare::check(&options.repo_root, &made)?;
        if !gaps.is_empty() {
            return Err(format!(
                "Prepared resources failed integrity check: {}",
                gaps.join("; ")
            ));
        }
        let target = options
            .output_dir
            .clone()
            .unwrap_or_else(|| paths.version_resources(&pins.version));
        activate_resources(&made, &target)?;
        Ok(())
    })();

    if options.cleanup_temp_java {
        cleanup_temporary_java(&resolved_java);
    }
    prep_result?;

    let resources_dir = options
        .output_dir
        .clone()
        .unwrap_or_else(|| paths.version_resources(&pins.version));
    let pruned_raw_cache = if options.prune_raw_after_prepare {
        prune_raw_downloads(&paths.minecraft_dir)?
    } else {
        false
    };

    Ok(BootstrapSummary {
        version: pins.version,
        resources_dir,
        files_verified: downloaded.files_verified,
        bytes_fetched: downloaded.bytes_fetched,
        java_source: resolved_java.source_label,
        pruned_raw_cache,
        already_prepared: false,
    })
}

/// Ensures raw official Mojang files (version JSON, client JAR, server JAR, libraries/natives,
/// asset index, and assets) for the pinned version in `lock_dir` exist and pass SHA-1 checks
/// inside `minecraft_dir`. Intended for offline-profile launcher preparation flows before
/// `rustxcraft_prepare` executes.
pub fn ensure_raw_minecraft(
    lock_dir: &Path,
    minecraft_dir: &Path,
    cancel: &AtomicBool,
    progress: &(dyn Fn(DownloadProgress) + Sync),
    log: &dyn Fn(&str),
) -> Result<DownloadedGameFiles, String> {
    let pins = VersionPins::from_lock_dir(lock_dir)?;
    log(&format!(
        "Bootstrapping raw Minecraft {} files from Mojang into {}",
        pins.version,
        minecraft_dir.display()
    ));
    let downloader = Downloader::new(DownloadConfig::default());
    downloader.download_minecraft(
        &MojangSources::live(),
        &pins,
        minecraft_dir,
        &TargetPlatform::current(),
        WantedResources::default(),
        cancel,
        progress,
    )
}

/// Validates an existing prepared resource folder using `rustxcraft_prepare::check`.
pub fn verify_prepared_resources(
    repo_root: &Path,
    resources_dir: &Path,
) -> Result<Vec<String>, String> {
    rustxcraft_prepare::check(repo_root, resources_dir)
}
