//! Clean-room universal archive & `.starling`/`.zip`/`.hmod`/`.png` content classifier and importer.

use crate::activation::activate_resources;
use crate::windows_paths::RustxCraftPaths;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

/// Content type detected inside an imported file or archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveKind {
    ResourcePack,
    DataPack,
    ShaderPack,
    World,
    Mod,
    NativeMod,
    PreparedResources,
    Skin,
    Unknown,
}

/// Result of inspecting an archive before extraction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveClassification {
    pub kind: ArchiveKind,
    /// Optional single top-level directory prefix inside the archive (`""` or `"Folder/"`).
    pub root_prefix: String,
}

/// Outcome of installing an imported archive into RustxCraft's game/resources directories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportResult {
    pub kind: ArchiveKind,
    pub destination: PathBuf,
    pub summary: String,
}

/// Inspects `path` via magic bytes and ZIP entries (without trusting filename extension alone)
/// to classify `.starling`, `.zip`, `.hmod`, `.hnmod`, and `.png` packages.
pub fn classify_archive(path: &Path) -> Result<ArchiveClassification, String> {
    let mut head = [0u8; 8];
    if File::open(path).is_ok_and(|mut f| f.read_exact(&mut head).is_ok())
        && head == *b"\x89PNG\r\n\x1a\n"
    {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::Skin,
            root_prefix: String::new(),
        });
    }

    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let archive = match ZipArchive::new(file) {
        Ok(zip) => zip,
        Err(_) => {
            return Ok(ArchiveClassification {
                kind: ArchiveKind::Unknown,
                root_prefix: String::new(),
            });
        }
    };

    let names: Vec<String> = archive
        .file_names()
        .filter_map(|n| n.ok().map(std::borrow::Cow::into_owned))
        .collect();

    if let Some(prefix) = find_marker(&names, "rustxcraft-resources.json")
        .or_else(|| find_marker(&names, "horizon-resources.json"))
    {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::PreparedResources,
            root_prefix: prefix,
        });
    }
    if let Some(prefix) = find_marker(&names, "rustxcraft-native.json")
        .or_else(|| find_marker(&names, "horizon-native.json"))
    {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::NativeMod,
            root_prefix: prefix,
        });
    }
    if let Some(prefix) = find_marker(&names, "rustxcraft-mod.toml")
        .or_else(|| find_marker(&names, "horizon-mod.toml"))
    {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::Mod,
            root_prefix: prefix,
        });
    }
    if ext == "hmod" {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::Mod,
            root_prefix: String::new(),
        });
    }
    if ext == "hnmod" {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::NativeMod,
            root_prefix: String::new(),
        });
    }
    if let Some(prefix) = find_marker(&names, "level.dat") {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::World,
            root_prefix: prefix,
        });
    }
    if let Some(prefix) = find_marker(&names, "pack.mcmeta") {
        let has_data = names
            .iter()
            .any(|n| n.starts_with(&format!("{prefix}data/")));
        let has_assets = names
            .iter()
            .any(|n| n.starts_with(&format!("{prefix}assets/")));
        let kind = if has_data && !has_assets {
            ArchiveKind::DataPack
        } else {
            ArchiveKind::ResourcePack
        };
        return Ok(ArchiveClassification {
            kind,
            root_prefix: prefix,
        });
    }
    if let Some(prefix) = find_dir_marker(&names, "shaders") {
        return Ok(ArchiveClassification {
            kind: ArchiveKind::ShaderPack,
            root_prefix: prefix,
        });
    }

    Ok(ArchiveClassification {
        kind: ArchiveKind::Unknown,
        root_prefix: String::new(),
    })
}

/// Classifies and safely installs `archive_path` into `paths` for `version`.
pub fn install_archive(
    archive_path: &Path,
    paths: &RustxCraftPaths,
    version: &str,
) -> Result<ImportResult, String> {
    let class = classify_archive(archive_path)?;
    let title = derive_title(archive_path, &class.root_prefix);
    let game_dir = &paths.game_dir;

    match class.kind {
        ArchiveKind::ResourcePack | ArchiveKind::DataPack | ArchiveKind::ShaderPack => {
            let (subdir, label) = match class.kind {
                ArchiveKind::ResourcePack => ("resourcepacks", "Resource pack"),
                ArchiveKind::DataPack => ("datapacks", "Data pack"),
                _ => ("shaderpacks", "Shader pack"),
            };
            let folder = game_dir.join(subdir);
            fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
            let dest = if class.root_prefix.is_empty() {
                let target = unique_path(&folder, &title, ".zip");
                fs::copy(archive_path, &target)
                    .map_err(|e| format!("{}: {e}", target.display()))?;
                target
            } else {
                let target = unique_path(&folder, &title, "");
                extract_zip_subset(archive_path, &class.root_prefix, &target, &[])?;
                target
            };
            Ok(ImportResult {
                kind: class.kind,
                destination: dest,
                summary: format!("{label} \"{title}\" imported"),
            })
        }
        ArchiveKind::World => {
            let saves = game_dir.join("saves");
            fs::create_dir_all(&saves).map_err(|e| format!("{}: {e}", saves.display()))?;
            let target = unique_path(&saves, &title, "");
            extract_zip_subset(archive_path, &class.root_prefix, &target, &["session.lock"])?;
            Ok(ImportResult {
                kind: ArchiveKind::World,
                destination: target,
                summary: format!("World \"{title}\" imported into saves/"),
            })
        }
        ArchiveKind::Mod => {
            let mods = game_dir.join("rustxcraft-mods");
            fs::create_dir_all(&mods).map_err(|e| format!("{}: {e}", mods.display()))?;
            let target = if class.root_prefix.is_empty() {
                let file = unique_path(&mods, &title, ".hmod");
                fs::copy(archive_path, &file).map_err(|e| format!("{}: {e}", file.display()))?;
                file
            } else {
                let dir = unique_path(&mods, &title, "");
                extract_zip_subset(archive_path, &class.root_prefix, &dir, &[])?;
                dir
            };
            Ok(ImportResult {
                kind: ArchiveKind::Mod,
                destination: target,
                summary: format!("Mod \"{title}\" imported"),
            })
        }
        ArchiveKind::NativeMod => {
            let mods = game_dir.join("rustxcraft-native-mods");
            fs::create_dir_all(&mods).map_err(|e| format!("{}: {e}", mods.display()))?;
            let target = unique_path(&mods, &title, ".hnmod");
            fs::copy(archive_path, &target).map_err(|e| format!("{}: {e}", target.display()))?;
            Ok(ImportResult {
                kind: ArchiveKind::NativeMod,
                destination: target,
                summary: format!("Native mod \"{title}\" imported"),
            })
        }
        ArchiveKind::PreparedResources => {
            let staged = paths
                .staging_dir
                .join(format!("import-{version}-{}", std::process::id()));
            if staged.exists() {
                let _ = fs::remove_dir_all(&staged);
            }
            extract_zip_subset(archive_path, &class.root_prefix, &staged, &[])?;
            normalize_prepared_manifest(&staged)?;
            let dest = paths.version_resources(version);
            activate_resources(&staged, &dest)?;
            Ok(ImportResult {
                kind: ArchiveKind::PreparedResources,
                destination: dest,
                summary: format!("Prepared Minecraft {version} resources imported and activated"),
            })
        }
        ArchiveKind::Skin => {
            let skins = game_dir.join("skins");
            fs::create_dir_all(&skins).map_err(|e| format!("{}: {e}", skins.display()))?;
            let target = unique_path(&skins, &title, ".png");
            fs::copy(archive_path, &target).map_err(|e| format!("{}: {e}", target.display()))?;
            Ok(ImportResult {
                kind: ArchiveKind::Skin,
                destination: target,
                summary: format!("Skin \"{title}\" imported"),
            })
        }
        ArchiveKind::Unknown => Err(format!(
            "Unrecognized archive or file format: {}",
            archive_path.display()
        )),
    }
}

fn normalize_prepared_manifest(staged: &Path) -> Result<(), String> {
    let rustxcraft = staged.join("rustxcraft-resources.json");
    let horizon = staged.join("horizon-resources.json");
    let manifest = if rustxcraft.is_file() {
        &rustxcraft
    } else if horizon.is_file() {
        &horizon
    } else {
        return Err("Prepared resources archive is missing a resource manifest".into());
    };
    let bytes = fs::read(manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    if bytes.iter().all(u8::is_ascii_whitespace)
        || serde_json::from_slice::<serde_json::Value>(&bytes).is_err()
    {
        return Err(format!(
            "Prepared resources manifest is empty or invalid JSON: {}",
            manifest.display()
        ));
    }
    if !rustxcraft.is_file() && horizon.is_file() {
        fs::copy(&horizon, &rustxcraft).map_err(|e| format!("{}: {e}", rustxcraft.display()))?;
    }
    let k_stamp = staged.join("rustxcraft-prepare.json");
    let h_stamp = staged.join("horizon-prepare.json");
    if !k_stamp.is_file() && h_stamp.is_file() {
        fs::copy(&h_stamp, &k_stamp).map_err(|e| format!("{}: {e}", k_stamp.display()))?;
    }
    Ok(())
}

fn find_marker(names: &[String], marker: &str) -> Option<String> {
    if names.iter().any(|n| n == marker) {
        return Some(String::new());
    }
    names.iter().find_map(|n| {
        let (top, rest) = n.split_once('/')?;
        (rest == marker).then(|| format!("{top}/"))
    })
}

fn find_dir_marker(names: &[String], dir: &str) -> Option<String> {
    let exact = format!("{dir}/");
    if names.iter().any(|n| n.starts_with(&exact)) {
        return Some(String::new());
    }
    names.iter().find_map(|n| {
        let (top, rest) = n.split_once('/')?;
        rest.starts_with(&exact).then(|| format!("{top}/"))
    })
}

fn derive_title(path: &Path, prefix: &str) -> String {
    let raw = if prefix.is_empty() {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "imported".to_owned())
    } else {
        prefix.trim_end_matches('/').to_owned()
    };
    let clean: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = clean.trim().trim_matches('.');
    if trimmed.is_empty() {
        "imported".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn unique_path(parent: &Path, stem: &str, ext: &str) -> PathBuf {
    let first = parent.join(format!("{stem}{ext}"));
    if !first.exists() {
        return first;
    }
    for idx in 1..10_000 {
        let candidate = parent.join(format!("{stem}-{idx}{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join(format!("{stem}-{}{ext}", std::process::id()))
}

fn extract_zip_subset(
    zip_path: &Path,
    prefix: &str,
    dest: &Path,
    skip_names: &[&str],
) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let file = File::open(zip_path).map_err(|e| format!("{}: {e}", zip_path.display()))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(enclosed) = entry.enclosed_name() else {
            return Err("Archive contains unsafe path traversal entry".into());
        };
        let normalized = enclosed.to_string_lossy().replace('\\', "/");
        let Some(rel) = normalized.strip_prefix(prefix) else {
            continue;
        };
        if rel.is_empty() || entry.is_dir() {
            continue;
        }
        if skip_names.contains(&rel) {
            continue;
        }
        let target = dest.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let mut out = File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        io::copy(&mut entry, &mut out).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let f = File::create(path).unwrap();
        let mut w = zip::ZipWriter::new(f);
        for (name, body) in entries {
            w.start_file(name, SimpleFileOptions::default()).unwrap();
            w.write_all(body).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn classifies_and_installs_starling_and_pack_archives() {
        let dir = tempdir().unwrap();
        let paths = RustxCraftPaths::from_roots(dir.path().join("data"), dir.path().join("cache"));

        let res_archive = dir.path().join("bundle.starling");
        make_zip(
            &res_archive,
            &[
                ("26.3/horizon-resources.json", br#"{"schema":7}"#),
                ("26.3/assets/minecraft/sounds.json", b"{}"),
            ],
        );
        let class = classify_archive(&res_archive).unwrap();
        assert_eq!(class.kind, ArchiveKind::PreparedResources);
        assert_eq!(class.root_prefix, "26.3/");

        let installed = install_archive(&res_archive, &paths, "26.3").unwrap();
        assert_eq!(installed.kind, ArchiveKind::PreparedResources);
        assert!(
            paths
                .version_resources("26.3")
                .join("horizon-resources.json")
                .is_file()
        );
        assert!(
            paths
                .version_resources("26.3")
                .join("rustxcraft-resources.json")
                .is_file()
        );

        let datapack = dir.path().join("my-datapack.starling");
        make_zip(
            &datapack,
            &[
                ("pack.mcmeta", b"{}"),
                ("data/test/functions/tick.mcfunction", b"say hi"),
            ],
        );
        let installed_dp = install_archive(&datapack, &paths, "26.3").unwrap();
        assert_eq!(installed_dp.kind, ArchiveKind::DataPack);
        assert!(installed_dp.destination.is_file());
    }
}
