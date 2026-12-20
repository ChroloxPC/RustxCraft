//! RustxCraft CLI core library: launch command construction, diagnostics, and command helpers.

use rustxcraft_accounts::{AccountsCatalog, LaunchSession, Profile};
use rustxcraft_resources::{
    RustxCraftPaths, TargetPlatform, VersionPins, classify_engine_compatibility,
    detect_available_javas, scan_local_versions,
};
use serde_json::json;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::write::SimpleFileOptions;

/// Parameters for building a `rustxcraft-client` engine launch command.
#[derive(Clone, Debug)]
pub struct LaunchOptions {
    pub repo_root: PathBuf,
    pub client_bin: Option<PathBuf>,
    pub resources_dir: Option<PathBuf>,
    pub server: Option<String>,
    pub offline_name: Option<String>,
    pub render_distance: Option<u32>,
}

/// Resolves the `rustxcraft-client` executable path on Windows or Unix.
pub fn resolve_client_binary(repo_root: &Path, explicit: Option<&Path>) -> PathBuf {
    if let Some(bin) = explicit {
        return bin.to_path_buf();
    }
    let exe_name = if cfg!(target_os = "windows") {
        "rustxcraft-client.exe"
    } else {
        "rustxcraft-client"
    };
    let release = repo_root.join("target/release").join(exe_name);
    if release.is_file() {
        return release;
    }
    let debug = repo_root.join("target/debug").join(exe_name);
    if debug.is_file() {
        return debug;
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join(exe_name);
        if sibling.is_file() {
            return sibling;
        }
    }
    PathBuf::from(exe_name)
}

/// Builds a `Command` that launches the RustxCraft Rust engine.
/// Always uses an offline/cracked player profile (`--name <username>`) so single-player,
/// LAN, and cracked/offline-mode servers (`online-mode=false`) work directly without Microsoft auth.
pub fn build_launch_command(
    opts: &LaunchOptions,
    paths: &RustxCraftPaths,
) -> Result<(Command, LaunchSession), String> {
    let pins = VersionPins::from_lock_dir(&opts.repo_root)?;
    let resources = opts
        .resources_dir
        .clone()
        .unwrap_or_else(|| paths.version_resources(&pins.version));
    let gaps = rustxcraft_prepare::check(&opts.repo_root, &resources)?;
    if !gaps.is_empty() {
        return Err(format!(
            "Resources at {} are incomplete ({}). Run `rustxcraft bootstrap` first.",
            resources.display(),
            gaps.join("; ")
        ));
    }

    let session = if let Some(name) = &opts.offline_name {
        if !rustxcraft_accounts::valid_offline_name(name) {
            return Err("Offline name must be 1–16 ASCII letters, digits, or underscores.".into());
        }
        LaunchSession::Offline {
            name: name.clone(),
            uuid: rustxcraft_accounts::offline_uuid_hex(name),
        }
    } else {
        let catalog = AccountsCatalog::load(&paths.accounts_dir)?;
        let session = catalog.prepare_launch_session();
        catalog.save(&paths.accounts_dir)?;
        session
    };

    let bin = resolve_client_binary(&opts.repo_root, opts.client_bin.as_deref());
    let mut cmd = Command::new(bin);
    cmd.arg("--resources").arg(&resources);
    cmd.arg("--game-dir").arg(&paths.game_dir);

    match &session {
        LaunchSession::Offline { name, .. } => {
            cmd.arg("--name").arg(name);
        }
    }
    if let Some(server) = &opts.server {
        cmd.arg("--server").arg(server);
    }
    if let Some(dist) = opts.render_distance {
        cmd.arg("--render-distance").arg(dist.to_string());
    }
    Ok((cmd, session))
}

/// Collects structured diagnostics for the current RustxCraft installation.
pub fn collect_diagnostics(repo_root: &Path, paths: &RustxCraftPaths) -> serde_json::Value {
    let pins = VersionPins::from_lock_dir(repo_root).ok();
    let version = pins
        .as_ref()
        .map_or_else(|| "unknown".to_owned(), |p| p.version.clone());
    let target_java_major = pins.as_ref().map_or(25, |p| p.java_major);
    let resources_dir = paths.version_resources(&version);
    let resource_gaps =
        rustxcraft_prepare::check(repo_root, &resources_dir).unwrap_or_else(|e| vec![e]);

    let catalog = AccountsCatalog::load(&paths.accounts_dir).unwrap_or_default();
    let active_profile = catalog.selected().map(|p| match p {
        Profile::Offline(o) => json!({"type": "offline", "name": o.name, "uuid": o.uuid}),
    });

    let target_java_home =
        rustxcraft_prepare::java::find_runtime(i64::from(target_java_major), &[])
            .ok()
            .map(|j| j.home().display().to_string());
    let detected_javas = detect_available_javas(paths, &[]);
    let local_versions = scan_local_versions(&paths.minecraft_dir, &TargetPlatform::current());
    let engine_compat =
        classify_engine_compatibility(Some(repo_root), &version, None, resource_gaps.is_empty());

    let discovered: Vec<serde_json::Value> = paths
        .discover_existing_minecraft_dirs()
        .into_iter()
        .map(|(label, path)| {
            json!({
                "launcher": label,
                "path": path.display().to_string(),
                "exists": path.exists(),
            })
        })
        .collect();

    json!({
        "project": "RustxCraft",
        "creator": "Chrolo",
        "host_os": std::env::consts::OS,
        "host_arch": std::env::consts::ARCH,
        "minecraft_version": version,
        "target_java_major": target_java_major,
        "paths": {
            "data_dir": paths.data_dir.display().to_string(),
            "cache_dir": paths.cache_dir.display().to_string(),
            "minecraft_dir": paths.minecraft_dir.display().to_string(),
            "resources_dir": resources_dir.display().to_string(),
            "accounts_dir": paths.accounts_dir.display().to_string(),
            "game_dir": paths.game_dir.display().to_string(),
        },
        "resources_ready": resource_gaps.is_empty(),
        "resource_gaps": resource_gaps,
        "target_java_home": target_java_home,
        "detected_javas": detected_javas,
        "local_minecraft_versions": local_versions,
        "engine_compatibility": engine_compat,
        "active_profile": active_profile,
        "profile_count": catalog.profiles().len(),
        "discovered_launchers": discovered,
    })
}

/// Exports a shareable, secret-free diagnostic ZIP bundle containing `diagnostics.json` plus
/// recent game logs and crash reports from `paths.game_dir`.
pub fn export_diagnostics_zip(
    repo_root: &Path,
    paths: &RustxCraftPaths,
    output_zip: &Path,
) -> Result<usize, String> {
    if let Some(parent) = output_zip.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let tmp_zip = output_zip.with_extension("zip.part");
    let report = collect_diagnostics(repo_root, paths);
    let report_bytes = serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?;

    let count = (|| -> Result<usize, String> {
        let file = File::create(&tmp_zip).map_err(|e| format!("{}: {e}", tmp_zip.display()))?;
        let mut writer = zip::ZipWriter::new(file);
        let opts = SimpleFileOptions::default();

        writer
            .start_file("diagnostics.json", opts)
            .map_err(|e| format!("Failed starting diagnostics.json in bundle: {e}"))?;
        writer
            .write_all(&report_bytes)
            .map_err(|e| format!("Failed writing diagnostics.json to bundle: {e}"))?;
        let mut entries = 1usize;

        for subdir in ["logs", "crash-reports"] {
            let folder = paths.game_dir.join(subdir);
            let Ok(read_dir) = fs::read_dir(&folder) else {
                continue;
            };
            let mut candidates: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
            for item in read_dir.flatten() {
                let p = item.path();
                if !p.is_file() {
                    continue;
                }
                let modified = item
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                candidates.push((modified, p));
            }
            candidates.sort_by_key(|a| std::cmp::Reverse(a.0));
            for (_, path) in candidates.into_iter().take(5) {
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if let Ok(mut bytes) = fs::read(&path) {
                    const MAX_LOG_BYTES: usize = 512 * 1024;
                    if bytes.len() > MAX_LOG_BYTES {
                        bytes.truncate(MAX_LOG_BYTES);
                    }
                    let zip_name = format!("{subdir}/{name}");
                    writer
                        .start_file(&zip_name, opts)
                        .map_err(|e| format!("Failed starting {zip_name} in bundle: {e}"))?;
                    writer
                        .write_all(&bytes)
                        .map_err(|e| format!("Failed writing {zip_name} to bundle: {e}"))?;
                    entries += 1;
                }
            }
        }

        writer
            .finish()
            .map_err(|e| format!("Failed finalizing {}: {e}", tmp_zip.display()))?;
        Ok(entries)
    })();

    match count {
        Ok(n) => {
            if output_zip.exists() {
                let _ = fs::remove_file(output_zip);
            }
            fs::rename(&tmp_zip, output_zip)
                .map_err(|e| format!("{}: {e}", output_zip.display()))?;
            Ok(n)
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp_zip);
            Err(e)
        }
    }
}

/// Locates the repository/release root containing `research-lock.json`.
pub fn find_repo_root(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(root) = explicit {
        if root.join("research-lock.json").is_file() {
            return Ok(root);
        }
        return Err(format!(
            "{} does not contain research-lock.json",
            root.display()
        ));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && dir.join("research-lock.json").is_file()
    {
        return Ok(dir.to_path_buf());
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    cwd.ancestors()
        .find(|d| d.join("research-lock.json").is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| "Could not find research-lock.json in current directory or ancestors; pass --repo-root PATH".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn make_prepared_fixture(root: &Path, resources: &Path) {
        fs::write(
            root.join("research-lock.json"),
            r#"{"minecraft":{"version":"26.3","manifest_sha1":"11f1aefe473eefba0af62e3286c33b692807b2eb","client_sha1":"e877b6a07acd633fb3bb475002175cec036e7b87","server_sha1":"33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c","java_major":25}}"#,
        )
        .unwrap();
        fs::create_dir_all(resources.join("assets/minecraft/textures/gui/title/background"))
            .unwrap();
        fs::create_dir_all(resources.join("assets/minecraft/font")).unwrap();
        fs::write(
            resources.join("rustxcraft-resources.json"),
            r#"{"schema":7,"minecraft":"26.3"}"#,
        )
        .unwrap();
        fs::write(
            resources.join("rustxcraft-prepare.json"),
            format!(
                r#"{{"output_version":{}}}"#,
                rustxcraft_prepare::OUTPUT_VERSION
            ),
        )
        .unwrap();
        fs::write(resources.join("assets/pack.mcmeta"), "{}").unwrap();
        fs::write(resources.join("assets/minecraft/sounds.json"), "{}").unwrap();
        fs::write(resources.join("assets/minecraft/font/unifont.zip"), "zip").unwrap();
        for pack in rustxcraft_prepare::BUILT_IN_PACKS {
            let p = resources.join("assets").join(pack);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "pack").unwrap();
        }
        // Minimal 16x16 valid PNG header for panorama_0..5 + overlay.
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend_from_slice(&16u32.to_be_bytes());
        png.extend_from_slice(&16u32.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        let bg = resources.join("assets/minecraft/textures/gui/title/background");
        for i in 0..6 {
            fs::write(bg.join(format!("panorama_{i}.png")), &png).unwrap();
        }
        fs::write(bg.join("panorama_overlay.png"), &png).unwrap();
    }

    #[test]
    fn builds_offline_multiplayer_launch_command_without_developer_single_player_lock() {
        let dir = tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));
        make_prepared_fixture(&repo, &paths.version_resources("26.3"));

        let mut catalog = AccountsCatalog::default();
        catalog.add_offline("ChroloWin").unwrap();
        catalog.save(&paths.accounts_dir).unwrap();

        let (cmd, session) = build_launch_command(
            &LaunchOptions {
                repo_root: repo.clone(),
                client_bin: Some(PathBuf::from("rustxcraft-client.exe")),
                resources_dir: None,
                server: Some("play.example.invalid:25565".into()),
                offline_name: None,
                render_distance: Some(12),
            },
            &paths,
        )
        .unwrap();

        assert!(matches!(session, LaunchSession::Offline { ref name, .. } if name == "ChroloWin"));
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args.contains(&"--name".to_owned()));
        assert!(args.contains(&"ChroloWin".to_owned()));
        assert!(args.contains(&"--server".to_owned()));
        assert!(!args.contains(&"--developer-single-player".to_owned()));
        assert!(!args.contains(&"--session-file".to_owned()));
    }
}
