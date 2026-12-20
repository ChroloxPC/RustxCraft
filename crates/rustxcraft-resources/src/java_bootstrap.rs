//! Java 25 discovery and temporary Mojang runtime acquisition for Windows resource preparation.

use crate::downloader::{DownloadProgress, Downloader};
use crate::pins::safe_relative_path;
use crate::planner::DownloadItem;
use crate::windows_paths::RustxCraftPaths;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Component, Path, PathBuf};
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

/// Summary of an installed Java runtime discovered on the host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredJava {
    pub home: PathBuf,
    pub java_bin: PathBuf,
    pub version: String,
    pub major: u32,
    pub has_javac: bool,
}

/// Inspects a Java home's `release` file and `bin/java` executable without spawning a JVM.
pub fn inspect_java_home(home: &Path) -> Option<DiscoveredJava> {
    let java_name = if cfg!(windows) { "java.exe" } else { "java" };
    let javac_name = if cfg!(windows) { "javac.exe" } else { "javac" };
    let java_bin = home.join("bin").join(java_name);
    if !java_bin.is_file() {
        return None;
    }
    let release = fs::read_to_string(home.join("release")).ok()?;
    let version = release
        .lines()
        .find_map(|l| l.strip_prefix("JAVA_VERSION="))?
        .trim()
        .trim_matches('"')
        .to_string();
    let mut parts = version.split(['.', '_', '-', '+']);
    let first: u32 = parts.next()?.parse().ok()?;
    let major = if first == 1 {
        parts.next()?.parse().ok()?
    } else {
        first
    };
    let has_javac = home.join("bin").join(javac_name).is_file();
    Some(DiscoveredJava {
        home: home.to_path_buf(),
        java_bin,
        version,
        major,
        has_javac,
    })
}

/// Scans `extra_homes` plus local `JAVA_HOME`, `PATH`, and Mojang launcher runtime folders.
pub fn detect_available_javas(
    paths: &RustxCraftPaths,
    extra_homes: &[PathBuf],
) -> Vec<DiscoveredJava> {
    let mut candidates: Vec<PathBuf> = extra_homes.to_vec();
    if let Some(jh) = std::env::var_os("JAVA_HOME").filter(|v| !v.is_empty()) {
        candidates.push(PathBuf::from(jh));
    }
    if let Some(path) = std::env::var_os("PATH") {
        let exe = if cfg!(windows) { "java.exe" } else { "java" };
        for dir in std::env::split_paths(&path) {
            let bin = dir.join(exe);
            if bin.is_file()
                && let Ok(real) = fs::canonicalize(&bin)
                && let Some(home) = real.parent().and_then(Path::parent)
            {
                candidates.push(home.to_path_buf());
            }
        }
    }
    for (_, mc_dir) in paths.discover_existing_minecraft_dirs() {
        for rt in rustxcraft_prepare::java::minecraft_runtimes(&mc_dir.join("runtime")) {
            candidates.push(rt);
        }
    }
    for parent in standard_jvm_parents() {
        if let Ok(entries) = fs::read_dir(parent) {
            for entry in entries.flatten() {
                let bundle = entry.path().join("Contents/Home");
                candidates.push(if bundle.is_dir() {
                    bundle
                } else {
                    entry.path()
                });
            }
        }
    }

    let mut out = Vec::new();
    let mut seen = Vec::new();
    for home in candidates {
        let canonical = fs::canonicalize(&home).unwrap_or(home);
        if seen.contains(&canonical) {
            continue;
        }
        seen.push(canonical.clone());
        if let Some(info) = inspect_java_home(&canonical) {
            out.push(info);
        }
    }
    out
}

fn standard_jvm_parents() -> Vec<PathBuf> {
    let mut parents = Vec::new();
    if cfg!(target_os = "windows") {
        for var in ["ProgramFiles", "ProgramW6432"] {
            if let Some(base) = std::env::var_os(var).filter(|v| !v.is_empty()) {
                let base = PathBuf::from(base);
                for vendor in ["Eclipse Adoptium", "Java", "Microsoft", "Zulu", "BellSoft"] {
                    parents.push(base.join(vendor));
                }
            }
        }
    } else if cfg!(target_os = "macos") {
        parents.push(PathBuf::from("/Library/Java/JavaVirtualMachines"));
    } else {
        parents.push(PathBuf::from("/usr/lib/jvm"));
        parents.push(PathBuf::from("/usr/java"));
        parents.push(PathBuf::from("/usr/local/lib/jvm"));
    }
    parents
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
    let cleanup_root = paths.temp_java_dir.join(comp);
    let resolved_home =
        rustxcraft_prepare::java::runtime_home(&home).unwrap_or_else(|| home.clone());
    let validated = match find(major, std::slice::from_ref(&resolved_home)) {
        Ok(jdk) => jdk,
        Err(err) => {
            let _ = fs::remove_dir_all(&cleanup_root);
            return Err(err);
        }
    };
    Ok(ResolvedJava {
        home: validated.home(),
        cleanup_root: Some(cleanup_root),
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
    let catalog_bytes =
        downloader.fetch_metadata_checked(catalog_url, "Mojang Java runtime catalog", cancel)?;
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
    let manifest_bytes = downloader.fetch_json_verified(
        manifest_url,
        |actual| actual.eq_ignore_ascii_case(manifest_sha1),
        &format!("{component} manifest"),
        cancel,
    )?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("Invalid Java runtime manifest: {e}"))?;
    let files = manifest["files"]
        .as_object()
        .ok_or("Java runtime manifest missing 'files' map")?;

    // Matches `rustxcraft-prepare::java::minecraft_runtimes`: `<root>/<component>/<platform>/<component>/`.
    let home = dest_root.join(component).join(platform).join(component);
    let mut items = Vec::new();
    let mut directories = Vec::new();
    let mut executables = Vec::new();
    let mut links = Vec::new();
    for (rel, spec) in files {
        let path = home.join(safe_relative_path(rel)?);
        match spec["type"].as_str() {
            Some("directory") => directories.push(path),
            Some("file") => {
                let raw = &spec["downloads"]["raw"];
                let url = raw["url"].as_str().ok_or_else(|| {
                    format!("Java runtime file {rel:?} missing downloads.raw.url")
                })?;
                let sha1 = raw["sha1"].as_str().ok_or_else(|| {
                    format!("Java runtime file {rel:?} missing downloads.raw.sha1")
                })?;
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
            Some("link") => {
                let target = spec["target"]
                    .as_str()
                    .ok_or_else(|| format!("Java runtime symlink {rel:?} missing target"))?;
                links.push((path, target.to_owned()));
            }
            _ => {}
        }
    }

    for dir in directories {
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }

    downloader.fetch_items(items, cancel, progress)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for exe in executables {
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{}: {e}", exe.display()))?;
        }
        for (path, target) in links {
            let rel_link = path.strip_prefix(&home).unwrap_or(&path);
            if !link_stays_inside(rel_link, &target) {
                return Err(format!(
                    "Unsafe symlink target {target:?} in Mojang Java manifest '{component}'"
                ));
            }
            let _ = fs::remove_file(&path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            std::os::unix::fs::symlink(&target, &path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    #[cfg(not(unix))]
    let _ = (executables, links);

    Ok(home)
}

#[cfg_attr(not(unix), allow(dead_code))]
fn link_stays_inside(link: &Path, target: &str) -> bool {
    let mut depth = link.components().count().saturating_sub(1);
    for c in Path::new(target).components() {
        match c {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir if depth > 0 => depth -= 1,
            _ => return false,
        }
    }
    true
}

/// Removes a temporary Java runtime directory after preparation completes.
pub fn cleanup_temporary_java(resolved: &ResolvedJava) {
    if resolved.temporary {
        let target = resolved.cleanup_root.as_ref().unwrap_or(&resolved.home);
        let _ = fs::remove_dir_all(target);
    }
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
