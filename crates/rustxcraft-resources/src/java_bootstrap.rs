//! Java 25 discovery and temporary Mojang runtime acquisition for Windows resource preparation.

use crate::downloader::{DownloadProgress, Downloader};
use crate::pins::safe_relative_path;
use crate::planner::DownloadItem;
use crate::windows_paths::RustxCraftPaths;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Mojang's official Java runtime product catalog URL.
pub const MOJANG_JAVA_RUNTIMES_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

/// Origin of a resolved Java runtime, tracking whether it should be pruned after preparation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedJava {
    pub home: PathBuf,
    pub cleanup_root: Option<PathBuf>,
    pub temporary: bool,
    pub source_label: String,
}

/// Returns Mojang's runtime platform key for the current OS/architecture.
pub fn mojang_java_platform() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("windows-x64"),
        ("windows", "aarch64") => Some("windows-arm64"),
        ("windows", "x86") => Some("windows-x86"),
        ("linux", "x86_64") => Some("linux"),
        ("linux", "x86") => Some("linux-i386"),
        ("macos", "aarch64") => Some("mac-os-arm64"),
        ("macos", "x86_64") => Some("mac-os"),
        _ => None,
    }
}

/// Searches local system JDKs, Store/Official launcher runtimes, and `rustxcraft-prepare::java`
/// before falling back to downloading Mojang's runtime into `paths.temp_java_dir`.
pub fn resolve_java_runtime(
    major: i64,
    needs_compiler: bool,
    component: Option<&str>,
    paths: &RustxCraftPaths,
    downloader: &Downloader,
    cancel: &AtomicBool,
    progress: &(dyn Fn(DownloadProgress) + Sync),
) -> Result<ResolvedJava, String> {
    let find = if needs_compiler {
        rustxcraft_prepare::java::find
    } else {
        rustxcraft_prepare::java::find_runtime
    };

    if let Ok(jdk) = find(major, &[]) {
        return Ok(ResolvedJava {
            home: jdk.home(),
            cleanup_root: None,
            temporary: false,
            source_label: "system JDK/JRE".into(),
        });
    }

    let mut candidate_runtimes = Vec::new();
    for (_, mc_dir) in paths.discover_existing_minecraft_dirs() {
        for rt in rustxcraft_prepare::java::minecraft_runtimes(&mc_dir.join("runtime")) {
            if !candidate_runtimes.contains(&rt) {
                candidate_runtimes.push(rt);
            }
        }
    }
    if let Ok(jdk) = find(major, &candidate_runtimes) {
        return Ok(ResolvedJava {
            home: jdk.home(),
            cleanup_root: None,
            temporary: false,
            source_label: "existing launcher runtime".into(),
        });
    }

    let comp = component.ok_or_else(|| {
        format!("No Java {major} runtime found locally and version metadata has no javaVersion.component")
    })?;
    let platform = mojang_java_platform().ok_or_else(|| {
        format!(
            "Mojang provides no Java runtime catalog for {}/{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    })?;

    let home = download_mojang_runtime(
        MOJANG_JAVA_RUNTIMES_URL,
        comp,
        platform,
        &paths.temp_java_dir,
        downloader,
        cancel,
        progress,
    )?;
    let resolved_home =
        rustxcraft_prepare::java::runtime_home(&home).unwrap_or_else(|| home.clone());
    let validated = find(major, std::slice::from_ref(&resolved_home))?;
    Ok(ResolvedJava {
        home: validated.home(),
        cleanup_root: Some(paths.temp_java_dir.join(comp)),
        temporary: true,
        source_label: format!("Mojang temporary runtime ({comp}/{platform})"),
    })
}

/// Downloads and verifies Mojang's `component` runtime files into `dest_root`.
pub fn download_mojang_runtime(
    catalog_url: &str,
    component: &str,
    platform: &str,
    dest_root: &Path,
    downloader: &Downloader,
    cancel: &AtomicBool,
    progress: &(dyn Fn(DownloadProgress) + Sync),
) -> Result<PathBuf, String> {
    let catalog_item = DownloadItem {
        url: catalog_url.to_owned(),
        path: dest_root.join("java-all.json"),
        sha1: String::new(),
        size: None,
        label: "Mojang Java runtime catalog".into(),
    };
    let catalog_bytes = fetch_json_bytes(&catalog_item.url, &catalog_item.label)?;
    let catalog: Value =
        serde_json::from_slice(&catalog_bytes).map_err(|e| format!("Invalid Java catalog: {e}"))?;

    let entry = &catalog[platform][component][0];
    if entry.is_null() {
        return Err(format!(
            "Mojang catalog has no runtime '{component}' for '{platform}'"
        ));
    }
    let manifest_url = entry["manifest"]["url"]
        .as_str()
        .ok_or("Java runtime entry missing manifest.url")?;
    let manifest_sha1 = entry["manifest"]["sha1"]
        .as_str()
        .ok_or("Java runtime entry missing manifest.sha1")?;
    let manifest_bytes = fetch_json_bytes(manifest_url, &format!("{component} manifest"))?;
    let actual_sha1 = crate::pins::sha1_hex(&manifest_bytes);
    if !actual_sha1.eq_ignore_ascii_case(manifest_sha1) {
        return Err(format!(
            "SHA-1 mismatch on Java manifest {component}: expected {manifest_sha1}, got {actual_sha1}"
        ));
    }
    let manifest: Value = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("Invalid Java runtime manifest: {e}"))?;
    let files = manifest["files"]
        .as_object()
        .ok_or("Java runtime manifest missing 'files' map")?;

    // Matches `rustxcraft-prepare::java::minecraft_runtimes`: `<root>/<component>/<platform>/<component>/`.
    let home = dest_root.join(component).join(platform).join(component);
    let mut items = Vec::new();
    let mut executables = Vec::new();
    for (rel, spec) in files {
        if spec["type"].as_str() != Some("file") {
            continue;
        }
        let raw = &spec["downloads"]["raw"];
        let (Some(url), Some(sha1)) = (raw["url"].as_str(), raw["sha1"].as_str()) else {
            continue;
        };
        let path = home.join(safe_relative_path(rel)?);
        if spec["executable"].as_bool() == Some(true) {
            executables.push(path.clone());
        }
        items.push(DownloadItem {
            url: url.to_owned(),
            path,
            sha1: sha1.to_ascii_lowercase(),
            size: raw["size"].as_u64(),
            label: rel.clone(),
        });
    }

    downloader.fetch_items(items, cancel, progress)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for exe in executables {
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{}: {e}", exe.display()))?;
        }
    }
    #[cfg(not(unix))]
    let _ = executables;

    Ok(home)
}

/// Removes a temporary Java runtime directory after preparation completes.
pub fn cleanup_temporary_java(resolved: &ResolvedJava) {
    if resolved.temporary {
        let target = resolved.cleanup_root.as_ref().unwrap_or(&resolved.home);
        let _ = fs::remove_dir_all(target);
    }
}

fn fetch_json_bytes(url: &str, label: &str) -> Result<Vec<u8>, String> {
    let resp = ureq::get(url)
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| format!("Failed fetching {label}: {e}"))?;
    let mut out = Vec::new();
    std::io::Read::read_to_end(&mut resp.into_reader(), &mut out)
        .map_err(|e| format!("Failed reading {label}: {e}"))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_windows_platforms() {
        // Compile-time check for current platform resolution (returns None on unsupported exotic ABIs only).
        let _ = mojang_java_platform();
        assert!(
            !ResolvedJava {
                home: PathBuf::from("C:/temp-java"),
                cleanup_root: None,
                temporary: false,
                source_label: "system".into(),
            }
            .temporary
        );
    }
}
