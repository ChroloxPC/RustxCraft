//! `rustxcraft`: Unified Windows-first CLI for RustxCraft (by chrolo).

use rustxcraft_accounts::{
    AccountsCatalog, AuthEndpoints, DevicePollResult, Profile, complete_minecraft_login,
    configured_client_id, default_secret_store, poll_device_code, request_device_code,
};
use rustxcraft_cli::{
    LaunchOptions, build_launch_command, collect_diagnostics, export_diagnostics_zip,
    find_repo_root,
};
use rustxcraft_resources::{
    BootstrapOptions, RustxCraftPaths, VersionPins, bootstrap_and_prepare, install_archive,
    verify_prepared_resources,
};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const HELP: &str = "\
RustxCraft — Native Windows Minecraft Java Edition Client (by chrolo)

Usage:
  rustxcraft bootstrap [--repo-root PATH] [--output PATH] [--prune-raw] [--keep-temp-java]
  rustxcraft check [--repo-root PATH] [--resources PATH]
  rustxcraft import <ARCHIVE> [--repo-root PATH] [--version VERSION]
  rustxcraft account list
  rustxcraft account add-offline <NAME>
  rustxcraft account select <KEY_OR_NAME>
  rustxcraft account remove <KEY_OR_NAME>
  rustxcraft account sign-in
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

fn cmd_bootstrap(args: &[String], paths: &RustxCraftPaths) -> Result<(), String> {
    let repo_root = find_repo_root(take_flag_value(args, "--repo-root")?.map(PathBuf::from))?;
    let mut opts = BootstrapOptions::for_root(repo_root);
    opts.output_dir = take_flag_value(args, "--output")?.map(PathBuf::from);
    opts.prune_raw_after_prepare = has_flag(args, "--prune-raw");
    opts.cleanup_temp_java = !has_flag(args, "--keep-temp-java");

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
    let store = default_secret_store(&paths.accounts_dir);
    let mut catalog = AccountsCatalog::load(&paths.accounts_dir)?;

    match sub {
        "list" => {
            let selected = catalog.selected_key.clone();
            let profiles = catalog.profiles();
            if profiles.is_empty() {
                println!("No profiles configured.");
                return Ok(());
            }
            for profile in profiles {
                let mark = if selected.as_deref() == Some(&profile.key()) {
                    "*"
                } else {
                    " "
                };
                match profile {
                    Profile::Microsoft(m) => {
                        println!("{mark} [Microsoft] {} ({})", m.name, m.uuid);
                    }
                    Profile::Offline(o) => {
                        println!("{mark} [Offline]   {} ({})", o.name, o.uuid);
                    }
                }
            }
            Ok(())
        }
        "add-offline" => {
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
            let removed = catalog.remove(store.as_ref(), key)?;
            catalog.save(&paths.accounts_dir)?;
            if removed {
                println!("Removed profile {key}");
            } else {
                println!("No profile matched {key}");
            }
            Ok(())
        }
        "sign-in" => {
            let client_id = configured_client_id().ok_or(
                "RUSTXCRAFT_MSA_CLIENT_ID is not set. Configure your Azure App client ID to sign in with Microsoft.",
            )?;
            let ep = AuthEndpoints::live();
            let prompt = request_device_code(&ep, &client_id)?;
            println!(
                "Open {} and enter code: {}",
                prompt.verification_uri, prompt.user_code
            );
            let mut interval = Duration::from_secs(prompt.interval_secs);
            let tokens = loop {
                std::thread::sleep(interval);
                match poll_device_code(&ep, &client_id, &prompt)? {
                    DevicePollResult::Pending => {}
                    DevicePollResult::SlowDown => interval += Duration::from_secs(5),
                    DevicePollResult::Authorized(tokens) => break tokens,
                }
            };
            let (profile, secrets) = complete_minecraft_login(&ep, &tokens)?;
            let saved = catalog.upsert_microsoft(store.as_ref(), profile, &secrets)?;
            catalog.save(&paths.accounts_dir)?;
            println!("Signed in as {}", saved.display_name());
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
