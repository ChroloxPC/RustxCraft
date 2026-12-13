//! RustxCraft CLI core library: launch command construction, diagnostics, and command helpers.

use rustxcraft_accounts::{
    AccountsCatalog, AuthEndpoints, LaunchSession, Profile, default_secret_store,
};
use rustxcraft_resources::{RustxCraftPaths, VersionPins};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Parameters for building a `kurizon-client` engine launch command.
#[derive(Clone, Debug)]
pub struct LaunchOptions {
    pub repo_root: PathBuf,
    pub client_bin: Option<PathBuf>,
    pub resources_dir: Option<PathBuf>,
    pub server: Option<String>,
    pub offline_name: Option<String>,
    pub render_distance: Option<u32>,
}

/// Resolves the `kurizon-client` executable path on Windows or Unix.
pub fn resolve_client_binary(repo_root: &Path, explicit: Option<&Path>) -> PathBuf {
    if let Some(bin) = explicit {
        return bin.to_path_buf();
    }
    let exe_name = if cfg!(target_os = "windows") {
        "kurizon-client.exe"
    } else {
        "kurizon-client"
    };
    let release = repo_root.join("target/release").join(exe_name);
    if release.is_file() {
        return release;
    }
    let debug = repo_root.join("target/debug").join(exe_name);
    if debug.is_file() {
        return debug;
    }
    PathBuf::from(exe_name)
}

/// Builds a `Command` that launches the Kurizon Rust engine for RustxCraft.
/// - Microsoft owner accounts pass `--session-file <one-shot-json>`.
/// - Offline profiles pass `--name <offline_name>` without `--developer-single-player`,
///   enabling single-player, LAN, and offline-mode (`online-mode=false`) servers while
///   allowing the engine to refuse online-mode servers cleanly.
pub fn build_launch_command(
    opts: &LaunchOptions,
    paths: &RustxCraftPaths,
) -> Result<(Command, LaunchSession), String> {
    let pins = VersionPins::from_lock_dir(&opts.repo_root)?;
    let resources = opts
        .resources_dir
        .clone()
        .unwrap_or_else(|| paths.version_resources(&pins.version));
    let gaps = kurizon_prepare::check(&opts.repo_root, &resources)?;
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
        let mut catalog = AccountsCatalog::load(&paths.accounts_dir)?;
        let store = default_secret_store(&paths.accounts_dir);
        let sessions_dir = paths.cache_dir.join("sessions");
        let session = catalog.prepare_launch_session(
            &AuthEndpoints::live(),
            rustxcraft_accounts::configured_client_id().as_deref(),
            store.as_ref(),
            &sessions_dir,
        )?;
        catalog.save(&paths.accounts_dir)?;
        session
    };

    let bin = resolve_client_binary(&opts.repo_root, opts.client_bin.as_deref());
    let mut cmd = Command::new(bin);
    cmd.arg("--resources").arg(&resources);
    cmd.arg("--game-dir").arg(&paths.game_dir);

    match &session {
        LaunchSession::Authenticated { session_file, .. } => {
            cmd.arg("--session-file").arg(session_file);
        }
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
    let resources_dir = paths.version_resources(&version);
    let resource_gaps =
        kurizon_prepare::check(repo_root, &resources_dir).unwrap_or_else(|e| vec![e]);

    let catalog = AccountsCatalog::load(&paths.accounts_dir).unwrap_or_default();
    let active_profile = catalog.selected().map(|p| match p {
        Profile::Microsoft(m) => json!({"type": "microsoft", "name": m.name, "uuid": m.uuid}),
        Profile::Offline(o) => json!({"type": "offline", "name": o.name, "uuid": o.uuid}),
    });

    let java_25 = kurizon_prepare::java::find_runtime(25, &[])
        .ok()
        .map(|j| j.home().display().to_string());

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
        "creator": "chrolo",
        "host_os": std::env::consts::OS,
        "host_arch": std::env::consts::ARCH,
        "minecraft_version": version,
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
        "java_25_home": java_25,
        "active_profile": active_profile,
        "profile_count": catalog.profiles().len(),
        "discovered_launchers": discovered,
    })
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
            resources.join("kurizon-resources.json"),
            r#"{"schema":7,"minecraft":"26.3"}"#,
        )
        .unwrap();
        fs::write(
            resources.join("kurizon-prepare.json"),
            format!(
                r#"{{"output_version":{}}}"#,
                kurizon_prepare::OUTPUT_VERSION
            ),
        )
        .unwrap();
        fs::write(resources.join("assets/pack.mcmeta"), "{}").unwrap();
        fs::write(resources.join("assets/minecraft/sounds.json"), "{}").unwrap();
        fs::write(resources.join("assets/minecraft/font/unifont.zip"), "zip").unwrap();
        for pack in kurizon_prepare::BUILT_IN_PACKS {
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
                client_bin: Some(PathBuf::from("kurizon-client.exe")),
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
