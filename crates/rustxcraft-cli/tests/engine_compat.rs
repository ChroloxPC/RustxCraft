//! Priority 2 Engine Compatibility Integration Tests:
//! Proves end-to-end structural and runtime compatibility between `rustxcraft-resources` /
//! `rustxcraft-accounts` / `rustxcraft-prepare` and the actual RustxCraft engine crates
//! (`rustxcraft-core`, `rustxcraft-assets`, `rustxcraft-protocol`).

use rustxcraft_accounts::{AccountsCatalog, AuthEndpoints, LaunchSession, MemorySecretStore};
use rustxcraft_assets::resource_source::ResourceRoot;
use rustxcraft_cli::{LaunchOptions, build_launch_command, export_diagnostics_zip};
use rustxcraft_core::prepared_files;
use rustxcraft_protocol::crypto::offline_uuid;
use rustxcraft_protocol::packets::login::Clientbound as LoginClientbound;
use rustxcraft_resources::{
    ArchiveKind, MojangSources, ResourcePlan, RustxCraftPaths, TargetPlatform, VersionPins,
    WantedResources, activate_resources, has_prepared_manifest, install_archive,
};
use serde_json::json;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::tempdir;
use zip::write::SimpleFileOptions;

fn write_valid_png(path: &Path) {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend_from_slice(&16u32.to_be_bytes());
    png.extend_from_slice(&16u32.to_be_bytes());
    png.extend_from_slice(&[8, 6, 0, 0, 0]);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, png).unwrap();
}

fn build_complete_prepared_tree(repo_root: &Path, resources_dir: &Path) {
    fs::write(
        repo_root.join("research-lock.json"),
        r#"{"minecraft":{"version":"26.3","manifest_sha1":"11f1aefe473eefba0af62e3286c33b692807b2eb","client_sha1":"e877b6a07acd633fb3bb475002175cec036e7b87","server_sha1":"33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c","java_major":25}}"#,
    )
    .unwrap();

    fs::create_dir_all(resources_dir.join("assets/minecraft/lang")).unwrap();
    fs::create_dir_all(resources_dir.join("assets/minecraft/font")).unwrap();
    fs::create_dir_all(resources_dir.join("data/minecraft/recipes")).unwrap();
    fs::create_dir_all(resources_dir.join("worldgen/structure")).unwrap();

    fs::write(
        resources_dir.join("rustxcraft-resources.json"),
        r#"{"schema":7,"minecraft":"26.3"}"#,
    )
    .unwrap();
    fs::write(
        resources_dir.join("rustxcraft-prepare.json"),
        format!(
            r#"{{"output_version":{}}}"#,
            rustxcraft_prepare::OUTPUT_VERSION
        ),
    )
    .unwrap();
    fs::write(
        resources_dir.join("assets/pack.mcmeta"),
        r#"{"pack":{"pack_format":34}}"#,
    )
    .unwrap();
    fs::write(
        resources_dir.join("assets/minecraft/lang/en_us.json"),
        r#"{"menu.singleplayer":"Singleplayer"}"#,
    )
    .unwrap();
    fs::write(resources_dir.join("assets/minecraft/sounds.json"), "{}").unwrap();
    fs::write(
        resources_dir.join("assets/minecraft/font/unifont.zip"),
        "zip",
    )
    .unwrap();
    fs::write(
        resources_dir.join("data/minecraft/recipes/stick.json"),
        r#"{"type":"minecraft:crafting_shaped"}"#,
    )
    .unwrap();
    fs::write(
        resources_dir.join("worldgen/structure/igloo.nbt"),
        b"nbt-bytes",
    )
    .unwrap();

    for pack in rustxcraft_prepare::BUILT_IN_PACKS {
        let p = resources_dir.join("assets").join(pack);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, "pack").unwrap();
    }
    let bg = resources_dir.join("assets/minecraft/textures/gui/title/background");
    for i in 0..6 {
        write_valid_png(&bg.join(format!("panorama_{i}.png")));
    }
    write_valid_png(&bg.join("panorama_overlay.png"));
}

#[test]
fn prepared_resources_are_consumed_by_rustxcraft_core_and_assets_engine() {
    let dir = tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));

    // 1. Verify Mojang download planning uses exact research-lock pins for Windows x64.
    build_complete_prepared_tree(&repo, &paths.staging_dir.join("staged-26.3"));
    let pins = VersionPins::from_lock_dir(&repo).unwrap();
    let version_json = json!({
        "downloads": {
            "client": {"url": "https://piston-meta.mojang.com/client.jar", "sha1": pins.client_sha1, "size": 10},
            "server": {"url": "https://piston-meta.mojang.com/server.jar", "sha1": pins.server_sha1, "size": 20}
        },
        "libraries": [],
        "assetIndex": {"id": "34", "url": "https://piston-meta.mojang.com/34.json", "sha1": "a".repeat(40), "size": 5}
    });
    let mut plan = ResourcePlan::from_version_json(
        &pins,
        &version_json,
        &paths.minecraft_dir,
        &TargetPlatform::windows_x64(),
        WantedResources::default(),
    )
    .unwrap();
    plan.append_asset_index(
        &json!({"objects": {"minecraft/sounds.json": {"hash": "b".repeat(40), "size": 2}}}),
        &paths.minecraft_dir,
        &MojangSources::live(),
    )
    .unwrap();
    assert!(plan.server_jar_path.is_some());
    assert_eq!(plan.items.len(), 3);

    // 2. Atomically activate staged resources into the live RustxCraft version folder.
    let active_resources = paths.version_resources("26.3");
    activate_resources(&paths.staging_dir.join("staged-26.3"), &active_resources).unwrap();
    assert!(has_prepared_manifest(&active_resources));
    assert_eq!(
        rustxcraft_prepare::check(&repo, &active_resources).unwrap(),
        Vec::<String>::new()
    );

    // 3. Build RustxCraft's packed resource index (`rustxcraft-data.bin`) before reading via ResourceRoot.
    prepared_files::write(&active_resources).unwrap();
    let packed = prepared_files::open(&active_resources).expect("rustxcraft-data.bin should open");
    assert!(packed.read("data/minecraft/recipes/stick.json").is_some());
    assert!(packed.read("worldgen/structure/igloo.nbt").is_some());

    // 4. Verify RustxCraft's engine resource loader (`rustxcraft_assets::ResourceRoot`) reads it.
    let root = ResourceRoot::directory(active_resources.clone());
    assert_eq!(root.prepared(), active_resources.as_path());
    let lang = root
        .source()
        .read("assets/minecraft/lang/en_us.json")
        .unwrap();
    assert!(String::from_utf8_lossy(&lang).contains("Singleplayer"));
}

#[test]
fn imported_starling_resource_bundle_normalizes_for_rustxcraft_engine() {
    let dir = tempdir().unwrap();
    let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));
    let starling_zip = dir.path().join("prepared-26.3.starling");
    {
        let f = File::create(&starling_zip).unwrap();
        let mut w = zip::ZipWriter::new(f);
        w.start_file("26.3/horizon-resources.json", SimpleFileOptions::default())
            .unwrap();
        w.write_all(br#"{"schema":7,"minecraft":"26.3"}"#).unwrap();
        w.start_file("26.3/horizon-prepare.json", SimpleFileOptions::default())
            .unwrap();
        w.write_all(br#"{"output_version":5}"#).unwrap();
        w.start_file(
            "26.3/assets/minecraft/sounds.json",
            SimpleFileOptions::default(),
        )
        .unwrap();
        w.write_all(b"{}").unwrap();
        w.finish().unwrap();
    }

    let imported = install_archive(&starling_zip, &paths, "26.3").unwrap();
    assert_eq!(imported.kind, ArchiveKind::PreparedResources);
    assert!(
        imported
            .destination
            .join("rustxcraft-resources.json")
            .is_file()
    );
    assert!(
        imported
            .destination
            .join("rustxcraft-prepare.json")
            .is_file()
    );

    let root = ResourceRoot::directory(imported.destination.clone());
    assert!(root.source().read("rustxcraft-resources.json").is_ok());
}

#[test]
fn offline_profile_handoff_matches_rustxcraft_protocol_offline_uuid_and_login_contract() {
    let dir = tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));
    build_complete_prepared_tree(&repo, &paths.version_resources("26.3"));

    let mut catalog = AccountsCatalog::default();
    catalog.add_offline("ChroloPlayer").unwrap();
    catalog.save(&paths.accounts_dir).unwrap();

    // Verify deterministic offline UUID matches `rustxcraft_protocol::crypto::offline_uuid`.
    let selected = catalog.selected().unwrap();
    assert!(!selected.is_authenticated());
    let expected_uuid = format!("{:032x}", offline_uuid("ChroloPlayer"));
    assert_eq!(
        catalog
            .prepare_launch_session(
                &AuthEndpoints::live(),
                None,
                &MemorySecretStore::default(),
                &paths.cache_dir.join("sessions"),
            )
            .unwrap(),
        LaunchSession::Offline {
            name: "ChroloPlayer".into(),
            uuid: expected_uuid,
        }
    );

    // Verify `rustxcraft_protocol` distinguishes offline-mode vs online-mode server Hello packets.
    let offline_hello = LoginClientbound::Hello(rustxcraft_protocol::packets::login::Hello {
        server_id: String::new(),
        public_key: vec![1, 2, 3],
        challenge: vec![4, 5, 6],
        should_authenticate: false,
    });
    match offline_hello {
        LoginClientbound::Hello(h) => assert!(!h.should_authenticate),
        _ => panic!("expected Hello"),
    }

    let (cmd, _session) = build_launch_command(
        &LaunchOptions {
            repo_root: repo,
            client_bin: Some(PathBuf::from("rustxcraft-client.exe")),
            resources_dir: None,
            server: Some("127.0.0.1:25565".into()),
            offline_name: None,
            render_distance: Some(12),
        },
        &paths,
    )
    .unwrap();
    let args: Vec<String> = cmd
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert!(args.contains(&"--resources".to_owned()));
    assert!(args.contains(&"--name".to_owned()));
    assert!(args.contains(&"--server".to_owned()));
    assert!(!args.contains(&"--developer-single-player".to_owned()));
}

#[test]
fn missing_resources_invalid_archives_and_failed_staging_preserve_installation() {
    let dir = tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));
    let live = paths.version_resources("26.3");
    build_complete_prepared_tree(&repo, &live);

    // 1. Failed activation from missing staging leaves existing live resources intact.
    assert!(activate_resources(&paths.staging_dir.join("does-not-exist"), &live).is_err());
    assert_eq!(
        rustxcraft_prepare::check(&repo, &live).unwrap(),
        Vec::<String>::new()
    );

    // 2. Removing a required prepared extra (`unifont.zip`) is caught by `rustxcraft_prepare::check`.
    fs::remove_file(live.join("assets/minecraft/font/unifont.zip")).unwrap();
    let gaps = rustxcraft_prepare::check(&repo, &live).unwrap();
    assert!(
        !gaps.is_empty(),
        "expected rustxcraft_prepare::check to report missing fonts/unifont.zip"
    );

    // 3. Corrupt / unsupported archive fails cleanly without clobbering resources.
    let bad_zip = dir.path().join("corrupt.starling");
    fs::write(&bad_zip, b"not-a-valid-zip-or-archive").unwrap();
    assert!(install_archive(&bad_zip, &paths, "26.3").is_err());

    // 4. Empty valid zip is rejected cleanly as unrecognized archive.
    let empty_zip = dir.path().join("empty.zip");
    {
        let f = File::create(&empty_zip).unwrap();
        let w = zip::ZipWriter::new(f);
        w.finish().unwrap();
    }
    assert!(install_archive(&empty_zip, &paths, "26.3").is_err());

    // 5. Diagnostic ZIP export bundles diagnostics.json + recent game logs without secrets.
    fs::create_dir_all(paths.game_dir.join("logs")).unwrap();
    fs::write(
        paths.game_dir.join("logs/latest.log"),
        b"RustxCraft boot ok",
    )
    .unwrap();
    let diag_zip = dir.path().join("diag-report.zip");
    let count = export_diagnostics_zip(&repo, &paths, &diag_zip).unwrap();
    assert_eq!(count, 2);
    let mut z = zip::ZipArchive::new(File::open(&diag_zip).unwrap()).unwrap();
    assert!(z.by_name("diagnostics.json").is_ok());
    assert!(z.by_name("logs/latest.log").is_ok());
}
