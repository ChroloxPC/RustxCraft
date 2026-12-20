//! `rustxcraft`: Unified Windows-first CLI for RustxCraft (by Chrolo).

use rustxcraft_accounts::{AccountsCatalog, Profile};
use rustxcraft_cli::{
    LaunchOptions, build_launch_command, collect_diagnostics, export_diagnostics_zip,
    find_repo_root,
};
use rustxcraft_resources::{
    BootstrapOptions, DEFAULT_MANIFEST_TTL_SECS, Downloader, InstallOptions, ManifestCache,
    MojangSources, RustxCraftPaths, TargetPlatform, VersionFilter, VersionPins, WantedResources,
    bootstrap_and_prepare, build_catalog, classify_engine_compatibility, inspect_version_disk,
    install_archive, install_version, scan_local_versions, verify_prepared_resources,
};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

const HELP: &str = "\
RustxCraft [RC] ❄ Christmas Winter — Native Minecraft Client (by Chrolo)

Usage:
  rustxcraft versions [--snapshots] [--old] [--search QUERY] [--refresh] [--json]
  rustxcraft install <VERSION> [--repo-root PATH] [--concurrency N] [--force] [--refresh] [--no-java] [--include-server] [--json]
  rustxcraft status [<VERSION>] [--repo-root PATH] [--json]
  rustxcraft bootstrap [--repo-root PATH] [--output PATH] [--prune-raw] [--keep-temp-java] [--cleanup-java] [--force]
  rustxcraft check [--repo-root PATH] [--resources PATH]
  rustxcraft import <ARCHIVE> [--repo-root PATH] [--version VERSION]
  rustxcraft account list
  rustxcraft account add-offline <NAME>
  rustxcraft account set-name <NAME>
  rustxcraft account rename <OLD_NAME> <NEW_NAME>
  rustxcraft account select <KEY_OR_NAME>
  rustxcraft account remove <KEY_OR_NAME>
  rustxcraft launch [--repo-root PATH] [--client-bin PATH] [--resources PATH] [--server HOST[:PORT]] [--offline-name NAME] [--render-distance N] [--dry-run]
  rustxcraft diagnostics [--repo-root PATH] [--export-zip PATH]
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        print!("{HELP}");
        return Ok(());
    };
    let rest: Vec<String> = args.collect();
    let paths = RustxCraftPaths::resolve();

    match cmd.as_str() {
        "-h" | "--help" | "help" => {
            print!("{HELP}");
            Ok(())
        }
        "versions" => cmd_versions(&rest, &paths),
        "install" => cmd_install(&rest, &paths),
        "status" => cmd_status(&rest, &paths),
        "bootstrap" => cmd_bootstrap(&rest, &paths),
        "check" => cmd_check(&rest, &paths),
        "import" => cmd_import(&rest, &paths),
        "account" => cmd_account(&rest, &paths),
        "launch" => cmd_launch(&rest, &paths),
        "diagnostics" => cmd_diagnostics(&rest, &paths),
        other => Err(format!(
            "Unknown subcommand {other:?}. Run `rustxcraft --help`."
        )),
    }
}

fn take_flag_value(args: &[String], flag: &str) -> Result<Option<String>, String> {
    for (idx, arg) in args.iter().enumerate() {
        if arg == flag {
            let val = args
                .get(idx + 1)
                .ok_or_else(|| format!("{flag} requires a value"))?;
            return Ok(Some(val.clone()));
        }
        if let Some(val) = arg.strip_prefix(&format!("{flag}=")) {
            return Ok(Some(val.to_owned()));
        }
    }
    Ok(None)
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn cmd_versions(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let snapshots = has_flag(args, "--snapshots");
    let old = has_flag(args, "--old");
    let refresh = has_flag(args, "--refresh");
    let as_json = has_flag(args, "--json");
    let search = take_flag_value(args, "--search")?;

    let cache = ManifestCache::in_cache_dir(&paths.cache_dir);
    let cancel = AtomicBool::new(false);
    let loaded = cache.load(
        &MojangSources::live(),
        Downloader::shared(),
        refresh,
        DEFAULT_MANIFEST_TTL_SECS,
        &cancel,
    )?;

    if let Some(err) = &loaded.refresh_error {
        eprintln!("warning: Mojang manifest refresh failed ({err}); using cached manifest");
    }

    let filter = VersionFilter {
        include_releases: true,
        include_snapshots: snapshots,
        include_old_beta: old,
        include_old_alpha: old,
        query: search,
    };
    let catalog = build_catalog(
        &loaded.manifest,
        &filter,
        &paths.minecraft_dir,
        &TargetPlatform::current(),
    );

    if as_json {
        let payload = serde_json::json!({
            "source": loaded.source,
            "fetched_at_unix": loaded.fetched_at_unix,
            "refresh_error": loaded.refresh_error,
            "latest": loaded.manifest.latest,
            "count": catalog.len(),
            "versions": catalog,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    println!(
        "Latest release: {} | Latest snapshot: {} | Showing {} version(s)",
        loaded.manifest.latest.release,
        loaded.manifest.latest.snapshot,
        catalog.len()
    );
    for entry in catalog {
        let date = entry.release_time.get(..10).unwrap_or("");
        let tag = if entry.is_latest_release {
            " [latest]"
        } else if entry.is_latest_snapshot {
            " [latest-snapshot]"
        } else {
            ""
        };
        println!(
            "{:<18} {:<10} {:<12} {:?}{}",
            entry.id,
            entry.kind.as_str(),
            date,
            entry.install_state,
            tag
        );
    }
    Ok(())
}

fn cmd_install(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let selector = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .ok_or("Usage: rustxcraft install <VERSION> [--refresh] [--force] [--no-java]")?;
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from)).ok();
    let mut opts = InstallOptions::new(selector);
    opts.repo_root = repo_root;
    opts.force = has_flag(args, "--force");
    opts.refresh_manifest = has_flag(args, "--refresh");
    opts.install_java = !has_flag(args, "--no-java");
    opts.include_server_jar = has_flag(args, "--include-server");
    if let Some(conc) = take_flag_value(args, "--concurrency")? {
        opts.concurrency = conc
            .parse::<usize>()
            .map_err(|_| format!("Invalid --concurrency value: {conc}"))?;
    }
    let as_json = has_flag(args, "--json");

    let cancel = AtomicBool::new(false);
    let summary = install_version(
        &opts,
        paths,
        &MojangSources::live(),
        &cancel,
        &|p| {
            if !as_json
                && p.files_total > 0
                && (p.files_done == p.files_total || p.files_done % 250 == 0)
            {
                println!(
                    "Progress: {}/{} files ({} / {} bytes)",
                    p.files_done, p.files_total, p.bytes_done, p.bytes_total
                );
            }
        },
        &|line| {
            if !as_json {
                println!("{line}");
            }
        },
    )?;

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "Installed Minecraft {} ({}) -> {}",
            summary.version,
            summary.kind.as_str(),
            summary.minecraft_dir.display()
        );
        println!(
            "Java required: {} ({}) | Native engine: {} ({})",
            summary.java_requirement.major_version,
            summary.java_requirement.component,
            if summary.compatibility.native_engine_supported {
                "supported"
            } else {
                "Java Edition only"
            },
            summary.compatibility.reason
        );
    }
    Ok(())
}

fn cmd_status(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from)).ok();
    let as_json = has_flag(args, "--json");
    let target = args.iter().find(|a| !a.starts_with('-')).cloned();
    let platform = TargetPlatform::current();

    if let Some(version) = target {
        let disk = inspect_version_disk(
            &paths.minecraft_dir,
            &version,
            &platform,
            WantedResources::default(),
        );
        let json_path = paths
            .minecraft_dir
            .join("versions")
            .join(&version)
            .join(format!("{version}.json"));
        let meta =
            rustxcraft_resources::VersionMetadata::from_file(&json_path, Some(&version)).ok();
        let compat = classify_engine_compatibility(
            repo_root.as_deref(),
            &version,
            meta.as_ref(),
            disk.state == rustxcraft_resources::InstallState::Installed,
        );
        if as_json {
            let out = serde_json::json!({ "disk": disk, "compatibility": compat });
            println!(
                "{}",
                serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
            );
        } else {
            println!("Version: {} | State: {:?}", disk.id, disk.state);
            println!("Compatibility: {}", compat.reason);
            for issue in disk.issues {
                println!("  issue: {issue}");
            }
        }
        return Ok(());
    }

    let local = scan_local_versions(&paths.minecraft_dir, &platform);
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&local).map_err(|e| e.to_string())?
        );
    } else if local.is_empty() {
        println!(
            "No Minecraft versions found in {}",
            paths.minecraft_dir.display()
        );
    } else {
        for v in local {
            println!("{:<18} {:?}", v.id, v.state);
        }
    }
    Ok(())
}

fn cmd_bootstrap(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from))?;
    let mut opts = BootstrapOptions::for_root(repo_root);
    opts.output_dir = take_flag_value(args, "--output")?.map(PathBuf::from);
    opts.prune_raw_after_prepare = has_flag(args, "--prune-raw");
    opts.cleanup_temp_java =
        has_flag(args, "--cleanup-java") || !has_flag(args, "--keep-temp-java");
    opts.force = has_flag(args, "--force");

    let cancel = AtomicBool::new(false);
    let summary = bootstrap_and_prepare(
        &opts,
        paths,
        &cancel,
        &|p| {
            if p.files_total > 0 && (p.files_done == p.files_total || p.files_done % 250 == 0) {
                println!(
                    "Progress: {}/{} files ({} / {} bytes)",
                    p.files_done, p.files_total, p.bytes_done, p.bytes_total
                );
            }
        },
        &|line| println!("{line}"),
    )?;

    println!(
        "RustxCraft bootstrap complete for Minecraft {} -> {}",
        summary.version,
        summary.resources_dir.display()
    );
    Ok(())
}

fn cmd_check(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from))?;
    let pins = VersionPins::from_lock_dir(&repo_root)?;
    let resources = take_flag_value(args, "--resources")?
        .map(PathBuf::from)
        .unwrap_or_else(|| paths.version_resources(&pins.version));
    let gaps = verify_prepared_resources(&repo_root, &resources)?;
    if gaps.is_empty() {
        println!(
            "OK: {} is complete and current for Minecraft {}",
            resources.display(),
            pins.version
        );
        Ok(())
    } else {
        for gap in &gaps {
            println!("MISSING: {gap}");
        }
        Err("Prepared resources are incomplete".into())
    }
}

fn cmd_import(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let archive = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .ok_or("Usage: rustxcraft import <ARCHIVE>")?;
    let version = if let Some(v) = take_flag_value(args, "--version")? {
        v
    } else {
        let root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from))?;
        VersionPins::from_lock_dir(&root)?.version
    };
    let result = install_archive(PathBuf::from(archive).as_path(), paths, &version)?;
    println!("{} -> {}", result.summary, result.destination.display());
    Ok(())
}

fn cmd_account(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("list");
    let mut catalog = AccountsCatalog::load(&paths.accounts_dir)?;

    match sub {
        "list" => {
            let selected = catalog.selected().map(|p| p.key());
            let profiles = catalog.profiles();
            if profiles.is_empty() {
                println!("No profiles configured (defaulting to offline \"Player\").");
                return Ok(());
            }
            for profile in profiles {
                let mark = if selected.as_deref() == Some(&profile.key()) {
                    "*"
                } else {
                    " "
                };
                match profile {
                    Profile::Offline(o) => {
                        println!("{mark} [Offline]   {} ({})", o.name, o.uuid);
                    }
                }
            }
            Ok(())
        }
        "add-offline" | "add" => {
            let name = args
                .get(1)
                .ok_or("Usage: rustxcraft account add-offline <NAME>")?;
            let profile = catalog.add_offline(name)?;
            catalog.save(&paths.accounts_dir)?;
            println!(
                "Added and selected offline profile: {}",
                profile.display_name()
            );
            Ok(())
        }
        "set-name" | "username" => {
            let name = args
                .get(1)
                .ok_or("Usage: rustxcraft account set-name <NAME>")?;
            let profile = catalog.set_active_username(name)?;
            catalog.save(&paths.accounts_dir)?;
            println!("Active username set to: {}", profile.display_name());
            Ok(())
        }
        "rename" => {
            let old = args
                .get(1)
                .ok_or("Usage: rustxcraft account rename <OLD_NAME> <NEW_NAME>")?;
            let new = args
                .get(2)
                .ok_or("Usage: rustxcraft account rename <OLD_NAME> <NEW_NAME>")?;
            let profile = catalog.rename_offline(old, new)?;
            catalog.save(&paths.accounts_dir)?;
            println!("Renamed profile to: {}", profile.display_name());
            Ok(())
        }
        "select" => {
            let key = args
                .get(1)
                .ok_or("Usage: rustxcraft account select <KEY_OR_NAME>")?;
            let profile = catalog.select(key)?;
            catalog.save(&paths.accounts_dir)?;
            println!("Selected profile: {}", profile.key());
            Ok(())
        }
        "remove" => {
            let key = args
                .get(1)
                .ok_or("Usage: rustxcraft account remove <KEY_OR_NAME>")?;
            let removed = catalog.remove(key)?;
            catalog.save(&paths.accounts_dir)?;
            if removed {
                println!("Removed profile {key}");
            } else {
                println!("No profile matched {key}");
            }
            Ok(())
        }
        other => Err(format!("Unknown account subcommand {other:?}")),
    }
}

fn cmd_launch(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from))?;
    let render_distance = take_flag_value(args, "--render-distance")?
        .map(|v| {
            v.parse::<u32>()
                .map_err(|_| format!("Invalid render distance: {v}"))
        })
        .transpose()?;
    let (mut cmd, session) = build_launch_command(
        &LaunchOptions {
            repo_root,
            client_bin: take_flag_value(args, "--client-bin")?.map(PathBuf::from),
            resources_dir: take_flag_value(args, "--resources")?.map(PathBuf::from),
            server: take_flag_value(args, "--server")?,
            offline_name: take_flag_value(args, "--offline-name")?,
            render_distance,
        },
        paths,
    )?;

    if has_flag(args, "--dry-run") {
        let args_list: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        println!("Program: {}", cmd.get_program().to_string_lossy());
        println!("Args:    {}", args_list.join(" "));
        println!("Session: {session:?}");
        return Ok(());
    }

    let status = cmd.status().map_err(|e| {
        format!(
            "Failed launching {}: {e}",
            cmd.get_program().to_string_lossy()
        )
    })?;
    if !status.success() {
        return Err(format!("Client exited with status {status}"));
    }
    Ok(())
}

fn cmd_diagnostics(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from))?;
    if let Some(zip_out) = take_flag_value(args, "--export-zip")?.map(PathBuf::from) {
        let count = export_diagnostics_zip(&repo_root, paths, &zip_out)?;
        println!(
            "Exported diagnostic ZIP ({count} entries) -> {}",
            zip_out.display()
        );
        return Ok(());
    }
    let report = collect_diagnostics(&repo_root, paths);
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    println!("{text}");
    Ok(())
}
