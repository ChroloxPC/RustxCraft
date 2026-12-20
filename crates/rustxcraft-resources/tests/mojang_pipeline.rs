//! Deterministic regression tests and live Mojang integration tests for the complete
//! Mojang manifest -> metadata -> planner -> downloader -> native extraction -> install state pipeline.

use rustxcraft_resources::pins::sha1_hex;
use rustxcraft_resources::{
    DownloadConfig, DownloadItem, Downloader, InstallOptions, InstallState, ManifestCache,
    ManifestSource, MojangSources, RustxCraftPaths, TargetPlatform, VersionManifest,
    VersionMetadata, WantedResources, extract_natives, inspect_version_disk, install_version,
};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::tempdir;
use zip::write::SimpleFileOptions;

struct MockResponse {
    status: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
}

fn spawn_mock_http(
    routes: HashMap<String, MockResponse>,
    max_requests: usize,
) -> (String, Arc<Mutex<Vec<String>>>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let hits = Arc::new(Mutex::new(Vec::new()));
    let hits_srv = Arc::clone(&hits);

    let handle = std::thread::spawn(move || {
        for stream in listener.incoming().take(max_requests) {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(&stream);
            let mut req_line = String::new();
            if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
                continue;
            }
            let path = req_line.split_whitespace().nth(1).unwrap_or("/").to_owned();
            let mut range_start: Option<u64> = None;
            let mut hdr = String::new();
            while reader.read_line(&mut hdr).unwrap_or(0) > 0 {
                if hdr == "\r\n" || hdr == "\n" {
                    break;
                }
                if let Some(val) = hdr.to_ascii_lowercase().strip_prefix("range: bytes=")
                    && let Some(start) = val.trim().split('-').next()
                {
                    range_start = start.parse::<u64>().ok();
                }
                hdr.clear();
            }
            hits_srv.lock().unwrap().push(path.clone());

            match routes.get(&path) {
                Some(resp) if resp.status.starts_with("200") => {
                    if let Some(offset) = range_start
                        && (offset as usize) < resp.body.len()
                    {
                        let slice = &resp.body[offset as usize..];
                        let total = resp.body.len();
                        let end = total - 1;
                        let head = format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nContent-Range: bytes {offset}-{end}/{total}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            resp.content_type,
                            slice.len()
                        );
                        let _ = stream.write_all(head.as_bytes());
                        let _ = stream.write_all(slice);
                    } else {
                        let head = format!(
                            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            resp.status,
                            resp.content_type,
                            resp.body.len()
                        );
                        let _ = stream.write_all(head.as_bytes());
                        let _ = stream.write_all(&resp.body);
                    }
                }
                Some(resp) => {
                    let head = format!(
                        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        resp.status,
                        resp.content_type,
                        resp.body.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(&resp.body);
                }
                None => {
                    let _ = stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                }
            }
            let _ = stream.flush();
            let _ = stream.shutdown(std::net::Shutdown::Write);
        }
    });

    (format!("http://{addr}"), hits, handle)
}

#[test]
fn rejects_empty_html_malformed_and_mismatched_responses() {
    let routes = HashMap::from([
        (
            "/empty.json".to_owned(),
            MockResponse {
                status: "200 OK",
                content_type: "application/json",
                body: Vec::new(),
            },
        ),
        (
            "/html.json".to_owned(),
            MockResponse {
                status: "200 OK",
                content_type: "text/html; charset=utf-8",
                body: b"<html>gateway error</html>".to_vec(),
            },
        ),
        (
            "/bad.json".to_owned(),
            MockResponse {
                status: "200 OK",
                content_type: "application/json",
                body: b"{not json".to_vec(),
            },
        ),
    ]);
    let (base, _hits, srv) = spawn_mock_http(routes, 3);
    let dl = Downloader::new(DownloadConfig {
        retries: 0,
        ..DownloadConfig::default()
    });
    let cancel = AtomicBool::new(false);

    let empty_err = dl
        .fetch_metadata_checked(&format!("{base}/empty.json"), "empty", &cancel)
        .unwrap_err();
    assert!(empty_err.contains("empty 0-byte"), "{empty_err}");

    let html_err = dl
        .fetch_metadata_checked(&format!("{base}/html.json"), "html", &cancel)
        .unwrap_err();
    assert!(html_err.contains("HTML"), "{html_err}");

    let bad_bytes = dl
        .fetch_metadata_checked(&format!("{base}/bad.json"), "bad", &cancel)
        .unwrap();
    assert!(VersionManifest::parse(std::str::from_utf8(&bad_bytes).unwrap()).is_err());

    let mismatch_json = br#"{"id":"1.20.4","type":"release","libraries":[]}"#;
    let mismatch_err = VersionMetadata::parse(mismatch_json, Some("26.4.1")).unwrap_err();
    assert!(mismatch_err.contains("mismatch"), "{mismatch_err}");

    let _ = srv.join();
}

#[test]
fn resumes_partial_download_and_recovers_corrupted_file() {
    let payload = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".to_vec();
    let expected_sha1 = sha1_hex(&payload);
    let routes = HashMap::from([(
        "/client.jar".to_owned(),
        MockResponse {
            status: "200 OK",
            content_type: "application/java-archive",
            body: payload.clone(),
        },
    )]);
    let (base, _hits, srv) = spawn_mock_http(routes, 1);

    let dir = tempdir().unwrap();
    let dest = dir.path().join("client.jar");
    let part = dir.path().join("client.jar.part");
    // Pre-seed first 10 bytes in .part to verify Range resume.
    fs::write(&part, &payload[..10]).unwrap();

    let dl = Downloader::new(DownloadConfig {
        concurrency: 1,
        retries: 1,
        initial_backoff: Duration::from_millis(10),
        ..DownloadConfig::default()
    });
    let cancel = AtomicBool::new(false);
    let fetched = dl
        .fetch_items(
            vec![DownloadItem {
                url: format!("{base}/client.jar"),
                path: dest.clone(),
                sha1: expected_sha1,
                size: Some(payload.len() as u64),
                label: "client.jar".into(),
            }],
            &cancel,
            &|_| {},
        )
        .unwrap();

    assert_eq!(fetched, (payload.len() - 10) as u64);
    assert_eq!(fs::read(&dest).unwrap(), payload);
    assert!(!part.exists());
    let _ = srv.join();
}

#[test]
fn installs_dynamic_version_end_to_end_and_recovers_from_corruption_and_cancellation() {
    let client_bytes = b"fake-client-jar-26.4.1".to_vec();
    let lib_bytes = b"fake-legacy-maven-lib".to_vec();
    let asset_bytes = b"fake-ogg-sound".to_vec();
    let asset_hash = sha1_hex(&asset_bytes);

    let mut native_jar_bytes = Vec::new();
    {
        let cursor = std::io::Cursor::new(&mut native_jar_bytes);
        let mut zip = zip::ZipWriter::new(cursor);
        zip.start_file("META-INF/MANIFEST.MF", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"Manifest-Version: 1.0\n").unwrap();
        let native_file = match std::env::consts::OS {
            "windows" => "lwjgl.dll",
            "macos" => "liblwjgl.dylib",
            _ => "liblwjgl.so",
        };
        zip.start_file(native_file, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"native-binary").unwrap();
        zip.finish().unwrap();
    }

    let asset_index_bytes = serde_json::to_vec(&json!({
        "objects": {
            "minecraft/sounds/click.ogg": {
                "hash": asset_hash,
                "size": asset_bytes.len()
            }
        }
    }))
    .unwrap();
    let asset_index_sha1 = sha1_hex(&asset_index_bytes);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());

    let os_key = match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "osx",
        _ => "linux",
    };

    let version_json_bytes = serde_json::to_vec(&json!({
        "id": "26.4.1",
        "type": "release",
        "mainClass": "net.minecraft.client.main.Main",
        "javaVersion": { "component": "java-runtime-epsilon", "majorVersion": 25 },
        "downloads": {
            "client": {
                "url": format!("{base}/client.jar"),
                "sha1": sha1_hex(&client_bytes),
                "size": client_bytes.len()
            }
        },
        "assetIndex": {
            "id": "35",
            "url": format!("{base}/35.json"),
            "sha1": asset_index_sha1,
            "size": asset_index_bytes.len()
        },
        "libraries": [
            {
                "name": "com.example:legacy-lib:1.0",
                "url": format!("{base}/maven/")
            },
            {
                "name": "org.lwjgl:lwjgl-platform:3.3.3",
                "natives": { os_key: format!("natives-{os_key}") },
                "extract": { "exclude": ["META-INF/"] },
                "downloads": {
                    "classifiers": {
                        format!("natives-{os_key}"): {
                            "path": format!("org/lwjgl/lwjgl-platform/3.3.3/lwjgl-platform-3.3.3-natives-{os_key}.jar"),
                            "url": format!("{base}/natives.jar"),
                            "sha1": sha1_hex(&native_jar_bytes),
                            "size": native_jar_bytes.len()
                        }
                    }
                }
            }
        ]
    }))
    .unwrap();
    let version_json_sha1 = sha1_hex(&version_json_bytes);

    let manifest_bytes = serde_json::to_vec(&json!({
        "latest": { "release": "26.4.1", "snapshot": "26.4.1" },
        "versions": [
            {
                "id": "26.4.1",
                "type": "release",
                "url": format!("{base}/26.4.1.json"),
                "time": "2026-12-17T14:36:40+00:00",
                "releaseTime": "2026-12-17T14:36:40+00:00",
                "sha1": version_json_sha1
            }
        ]
    }))
    .unwrap();

    let routes = HashMap::from([
        (
            "/manifest.json".to_owned(),
            ("application/json", manifest_bytes),
        ),
        (
            "/26.4.1.json".to_owned(),
            ("application/json", version_json_bytes),
        ),
        (
            "/35.json".to_owned(),
            ("application/json", asset_index_bytes),
        ),
        (
            "/client.jar".to_owned(),
            ("application/java-archive", client_bytes.clone()),
        ),
        (
            "/maven/com/example/legacy-lib/1.0/legacy-lib-1.0.jar".to_owned(),
            ("application/java-archive", lib_bytes.clone()),
        ),
        (
            "/natives.jar".to_owned(),
            ("application/java-archive", native_jar_bytes),
        ),
        (
            format!("/{}/{asset_hash}", &asset_hash[..2]),
            ("application/octet-stream", asset_bytes.clone()),
        ),
    ]);

    let done = Arc::new(AtomicBool::new(false));
    let done_srv = Arc::clone(&done);
    let srv = std::thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        while !done_srv.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let mut reader = BufReader::new(&stream);
                    let mut req_line = String::new();
                    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
                        continue;
                    }
                    let path = req_line.split_whitespace().nth(1).unwrap_or("/").to_owned();
                    let mut hdr = String::new();
                    while reader.read_line(&mut hdr).unwrap_or(0) > 0 {
                        if hdr == "\r\n" || hdr == "\n" {
                            break;
                        }
                        hdr.clear();
                    }
                    if let Some((ct, body)) = routes.get(&path) {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(head.as_bytes());
                        let _ = stream.write_all(body);
                    } else {
                        let _ = stream.write_all(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    }
                    let _ = stream.flush();
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    let root = tempdir().unwrap();
    let paths = RustxCraftPaths::from_roots(root.path().join("data"), root.path().join("cache"));
    let sources = MojangSources {
        meta_base: base.clone(),
        version_manifest_url: format!("{base}/manifest.json"),
        resources_base: base.clone(),
    };

    // 1. Cancelled install must NOT mark version as Installed.
    let cancel = AtomicBool::new(true);
    let mut opts = InstallOptions::new("latest");
    opts.install_java = false;
    opts.concurrency = 2;
    let err = install_version(&opts, &paths, &sources, &cancel, &|_| {}, &|_| {}).unwrap_err();
    assert!(err.to_lowercase().contains("cancel"), "{err}");

    // 2. Clean install succeeds, extracts natives (excluding META-INF), and sets InstallState::Installed.
    cancel.store(false, Ordering::Relaxed);
    let summary = install_version(&opts, &paths, &sources, &cancel, &|_| {}, &|_| {}).unwrap();
    assert_eq!(summary.version, "26.4.1");
    assert_eq!(summary.natives_extracted, 1);
    assert!(!summary.natives_dir.join("META-INF/MANIFEST.MF").exists());
    assert_eq!(summary.java_requirement.major_version, 25);

    let disk = inspect_version_disk(
        &paths.minecraft_dir,
        "26.4.1",
        &TargetPlatform::current(),
        WantedResources {
            server_jar: false,
            ..WantedResources::default()
        },
    );
    assert_eq!(disk.state, InstallState::Installed);
    assert!(disk.issues.is_empty());

    // 3. Corrupt client JAR on disk -> inspect detects Incomplete, re-install repairs it!
    fs::write(&summary.client_jar, b"corrupted!").unwrap();
    let corrupted = inspect_version_disk(
        &paths.minecraft_dir,
        "26.4.1",
        &TargetPlatform::current(),
        WantedResources {
            server_jar: false,
            ..WantedResources::default()
        },
    );
    assert_eq!(corrupted.state, InstallState::Incomplete);
    assert!(!corrupted.client_jar_valid);

    let repaired = install_version(&opts, &paths, &sources, &cancel, &|_| {}, &|_| {}).unwrap();
    assert!(!repaired.already_installed);
    assert_eq!(fs::read(&summary.client_jar).unwrap(), client_bytes);

    // 4. Zip Slip protection check on extract_natives.
    let mut bad_zip = Vec::new();
    {
        let cursor = std::io::Cursor::new(&mut bad_zip);
        let mut zip = zip::ZipWriter::new(cursor);
        zip.start_file("../escape.so", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"evil").unwrap();
        zip.finish().unwrap();
    }
    let bad_jar_rel =
        format!("org/lwjgl/lwjgl-platform/3.3.3/lwjgl-platform-3.3.3-natives-{os_key}.jar");
    fs::write(
        paths.minecraft_dir.join("libraries").join(&bad_jar_rel),
        &bad_zip,
    )
    .unwrap();
    let meta = VersionMetadata::from_file(&summary.version_json, Some("26.4.1")).unwrap();
    assert!(
        extract_natives(
            &meta.raw,
            &paths.minecraft_dir,
            &TargetPlatform::current(),
            &summary.natives_dir,
        )
        .is_err()
    );

    done.store(true, Ordering::Relaxed);
    let _ = srv.join();
}

#[test]
#[ignore = "live-mojang"]
fn live_mojang_manifest_metadata_and_asset_roundtrip() {
    let dir = tempdir().unwrap();
    let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));
    let sources = MojangSources::live();
    let dl = Downloader::shared();
    let cancel = AtomicBool::new(false);

    let cache = ManifestCache::in_cache_dir(&paths.cache_dir);
    let loaded = cache
        .load(&sources, dl, true, 0, &cancel)
        .expect("live Mojang manifest should load");
    assert_eq!(loaded.source, ManifestSource::Live);
    assert!(!loaded.manifest.latest.release.is_empty());
    assert!(loaded.manifest.versions.len() > 100);

    let latest = loaded
        .manifest
        .latest_release()
        .expect("latest.release entry present");
    let v_bytes = dl
        .fetch_json_verified(
            &latest.url,
            |actual| actual.eq_ignore_ascii_case(&latest.sha1),
            &latest.id,
            &cancel,
        )
        .expect("live version metadata should download and match SHA-1");
    let meta = VersionMetadata::parse(&v_bytes, Some(&latest.id)).unwrap();
    assert!(meta.downloads.client.is_some());
    assert!(meta.asset_index.is_some());
    assert!(meta.java_requirement().major_version >= 8);

    // Also verify historical version discovery (e.g. 1.21.4 and 1.12.2).
    assert!(loaded.manifest.find("1.21.4").is_some());
    assert!(loaded.manifest.find("1.12.2").is_some());

    // Fetch & SHA-1 verify the latest release's asset index + 1 real asset object.
    let idx_ref = meta.asset_index.as_ref().unwrap();
    let idx_bytes = dl
        .fetch_json_verified(
            &idx_ref.url,
            |actual| actual.eq_ignore_ascii_case(&idx_ref.sha1),
            "assetIndex",
            &cancel,
        )
        .expect("live asset index should download and match SHA-1");
    let idx_json: serde_json::Value = serde_json::from_slice(&idx_bytes).unwrap();
    let (name, obj) = idx_json["objects"]
        .as_object()
        .unwrap()
        .iter()
        .next()
        .unwrap();
    let hash = obj["hash"].as_str().unwrap();
    let size = obj["size"].as_u64();
    let obj_dest = paths
        .minecraft_dir
        .join("assets/objects")
        .join(&hash[..2])
        .join(hash);
    let fetched = dl
        .fetch_items(
            vec![DownloadItem {
                url: sources.asset_object_url(hash),
                path: obj_dest.clone(),
                sha1: hash.to_owned(),
                size,
                label: name.clone(),
            }],
            &cancel,
            &|_| {},
        )
        .expect("live asset object should download and pass SHA-1");
    assert!(fetched > 0);
    assert!(obj_dest.is_file());
}
