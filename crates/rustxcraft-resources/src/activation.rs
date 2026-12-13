//! Atomic prepared-resource activation, rollback recovery, and cache cleanup.

use std::fs;
use std::path::{Path, PathBuf};

/// Manifest names accepted when validating prepared engine resource folders.
pub const RESOURCE_MANIFEST_NAMES: [&str; 2] =
    ["rustxcraft-resources.json", "horizon-resources.json"];

/// Returns true if `dir` contains a recognized prepared-resource manifest.
pub fn has_prepared_manifest(dir: &Path) -> bool {
    RESOURCE_MANIFEST_NAMES
        .iter()
        .any(|name| dir.join(name).is_file())
}

/// Atomically replaces `destination` with `staged_dir` using a sibling backup folder
/// (`.<name>.rustxcraft-previous`) so an interrupted swap or failed rename never loses working resources.
pub fn activate_resources(staged_dir: &Path, destination: &Path) -> Result<(), String> {
    if staged_dir == destination {
        return Ok(());
    }

    let parent = destination.parent().ok_or_else(|| {
        format!(
            "Destination has no parent directory: {}",
            destination.display()
        )
    })?;
    let name = destination
        .file_name()
        .ok_or_else(|| {
            format!(
                "Destination has no directory name: {}",
                destination.display()
            )
        })?
        .to_string_lossy();
    let backup = parent.join(format!(".{name}.rustxcraft-previous"));

    fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;

    // Recover from a previous crash between moving destination -> backup and staged -> destination.
    if backup.exists() && !destination.exists() {
        fs::rename(&backup, destination).map_err(|e| {
            format!(
                "Failed recovering previous resources from {}: {e}",
                backup.display()
            )
        })?;
    }
    if !staged_dir.is_dir() {
        return Err(format!(
            "Staged resources directory does not exist: {}",
            staged_dir.display()
        ));
    }
    if backup.exists() {
        fs::remove_dir_all(&backup)
            .map_err(|e| format!("Failed removing stale backup {}: {e}", backup.display()))?;
    }

    let had_previous = destination.exists();
    if had_previous {
        fs::rename(destination, &backup)
            .map_err(|e| format!("Failed moving existing resources to backup: {e}"))?;
    }

    if let Err(err) = fs::rename(staged_dir, destination) {
        if had_previous {
            if let Err(restore_err) = fs::rename(&backup, destination) {
                return Err(format!(
                    "Failed activating resources ({err}); backup remains at {} (restore failed: {restore_err})",
                    backup.display()
                ));
            }
            return Err(format!(
                "Failed activating resources ({err}); previous resources restored"
            ));
        }
        return Err(format!("Failed activating resources: {err}"));
    }

    if had_previous {
        let _ = fs::remove_dir_all(&backup);
    }
    Ok(())
}

/// Removes raw downloaded Mojang artifacts safely via an atomic rename-aside before deletion.
pub fn prune_raw_downloads(minecraft_dir: &Path) -> Result<bool, String> {
    if !minecraft_dir.exists() {
        return Ok(false);
    }
    let aside = PathBuf::from(format!("{}.pruning", minecraft_dir.display()));
    if aside.exists() {
        let _ = fs::remove_dir_all(&aside);
    }
    fs::rename(minecraft_dir, &aside).map_err(|e| {
        format!(
            "Failed moving {} aside for cleanup: {e}",
            minecraft_dir.display()
        )
    })?;
    fs::remove_dir_all(&aside).map_err(|e| format!("Failed deleting {}: {e}", aside.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn activates_atomically_and_recovers_interrupted_swap() {
        let root = tempdir().unwrap();
        let target = root.path().join("resources").join("26.3");
        let staged = root.path().join("staged");

        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("rustxcraft-resources.json"), r#"{"schema":7}"#).unwrap();

        // Missing staged directory must restore/preserve old target.
        assert!(activate_resources(&staged, &target).is_err());
        assert!(has_prepared_manifest(&target));

        // Valid staged directory replaces old target and cleans backup.
        fs::create_dir_all(&staged).unwrap();
        fs::write(
            staged.join("rustxcraft-resources.json"),
            r#"{"schema":7,"new":true}"#,
        )
        .unwrap();
        activate_resources(&staged, &target).unwrap();
        assert!(!staged.exists());
        assert!(
            !root
                .path()
                .join("resources/.26.3.rustxcraft-previous")
                .exists()
        );
        let body = fs::read_to_string(target.join("rustxcraft-resources.json")).unwrap();
        assert!(body.contains("\"new\":true"));
    }

    #[test]
    fn recovers_leftover_backup_when_destination_is_absent() {
        let root = tempdir().unwrap();
        let res_dir = root.path().join("resources");
        fs::create_dir_all(&res_dir).unwrap();
        let target = res_dir.join("26.3");
        let backup = res_dir.join(".26.3.rustxcraft-previous");
        fs::create_dir_all(&backup).unwrap();
        fs::write(backup.join("rustxcraft-resources.json"), "good").unwrap();

        // Missing staged directory triggers recovery of backup -> target before failing.
        assert!(activate_resources(&root.path().join("missing"), &target).is_err());
        assert_eq!(
            fs::read_to_string(target.join("rustxcraft-resources.json")).unwrap(),
            "good"
        );
    }
}
