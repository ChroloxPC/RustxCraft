//! Profile catalog (`accounts.json`) for offline & cracked Minecraft profiles.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// Default username used if the player has not chosen one yet.
pub fn default_player_name() -> &'static str {
    "Player"
}

/// Public metadata for an offline/cracked player profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfflineProfile {
    pub name: String,
    pub uuid: String,
}

/// Active player profile selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Profile {
    Offline(OfflineProfile),
}

impl Profile {
    /// Stable selection key (`offline:<name>`).
    pub fn key(&self) -> String {
        match self {
            Self::Offline(o) => format!("offline:{}", o.name),
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Offline(o) => &o.name,
        }
    }

    pub fn uuid(&self) -> &str {
        match self {
            Self::Offline(o) => &o.uuid,
        }
    }
}

/// Session launch handoff passed to `rustxcraft-client` or Mojang Java Edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchSession {
    Offline { name: String, uuid: String },
}

/// Persisted `accounts.json` offline profile catalog (ignores any legacy fields cleanly).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountsCatalog {
    #[serde(default)]
    pub offline: Vec<OfflineProfile>,
    pub selected_key: Option<String>,
}

impl AccountsCatalog {
    /// Loads `accounts.json` from `dir`, returning default catalog if absent.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let path = dir.join("accounts.json");
        match fs::read_to_string(&path) {
            Ok(text) => {
                serde_json::from_str(&text).map_err(|e| format!("Invalid {}: {e}", path.display()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Atomically saves `accounts.json` to `dir`.
    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let path = dir.join("accounts.json");
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        write_private_atomic(&path, text.as_bytes())
    }

    /// Lists all configured offline profiles.
    pub fn profiles(&self) -> Vec<Profile> {
        self.offline.iter().cloned().map(Profile::Offline).collect()
    }

    /// Returns the currently selected profile, falling back to the first saved offline profile if
    /// the previous selection key belonged to a removed profile.
    pub fn selected(&self) -> Option<Profile> {
        if let Some(key) = self.selected_key.as_deref()
            && let Some(found) = self.profiles().into_iter().find(|p| p.key() == key)
        {
            return Some(found);
        }
        self.offline.first().cloned().map(Profile::Offline)
    }

    /// Adds (or selects if already present) an offline profile with customizable username `name`.
    pub fn add_offline(&mut self, name: &str) -> Result<Profile, String> {
        let trimmed = name.trim();
        if !valid_offline_name(trimmed) {
            return Err(
                "Player username must be 1–16 ASCII letters, digits, or underscores.".to_owned(),
            );
        }
        let uuid = offline_uuid_hex(trimmed);
        let profile = OfflineProfile {
            name: trimmed.to_owned(),
            uuid,
        };
        if !self.offline.iter().any(|o| o.name == profile.name) {
            self.offline.push(profile.clone());
        }
        self.selected_key = Some(format!("offline:{}", profile.name));
        Ok(Profile::Offline(profile))
    }

    /// Renames an existing offline profile (or adds `new_name` if `old_key_or_name` is absent),
    /// computing the new offline UUID and keeping it selected.
    pub fn rename_offline(
        &mut self,
        old_key_or_name: &str,
        new_name: &str,
    ) -> Result<Profile, String> {
        let trimmed = new_name.trim();
        if !valid_offline_name(trimmed) {
            return Err(
                "Player username must be 1–16 ASCII letters, digits, or underscores.".to_owned(),
            );
        }
        let new_uuid = offline_uuid_hex(trimmed);
        let old_name = old_key_or_name
            .strip_prefix("offline:")
            .unwrap_or(old_key_or_name);
        if self
            .offline
            .iter()
            .any(|o| o.name == trimmed && o.name != old_name)
        {
            return self.select(trimmed);
        }
        if let Some(existing) = self.offline.iter_mut().find(|o| o.name == old_name) {
            existing.name = trimmed.to_owned();
            existing.uuid = new_uuid;
            let updated = existing.clone();
            self.selected_key = Some(format!("offline:{}", updated.name));
            Ok(Profile::Offline(updated))
        } else {
            self.add_offline(trimmed)
        }
    }

    /// Updates the currently selected offline profile username (or creates one if none exists).
    pub fn set_active_username(&mut self, new_name: &str) -> Result<Profile, String> {
        if let Some(Profile::Offline(current)) = self.selected() {
            self.rename_offline(&current.name, new_name)
        } else {
            self.add_offline(new_name)
        }
    }

    /// Selects an existing profile by key (`offline:<name>`) or display name.
    pub fn select(&mut self, key_or_name: &str) -> Result<Profile, String> {
        let found = self
            .profiles()
            .into_iter()
            .find(|p| p.key() == key_or_name || p.display_name() == key_or_name)
            .ok_or_else(|| format!("No profile found matching {key_or_name:?}"))?;
        self.selected_key = Some(found.key());
        Ok(found)
    }

    /// Removes a profile by key or name.
    pub fn remove(&mut self, key_or_name: &str) -> Result<bool, String> {
        let Some(target) = self
            .profiles()
            .into_iter()
            .find(|p| p.key() == key_or_name || p.display_name() == key_or_name)
        else {
            return Ok(false);
        };
        let Profile::Offline(off) = &target;
        self.offline.retain(|o| o.name != off.name);
        if self.selected_key.as_deref() == Some(&target.key()) {
            self.selected_key = self.profiles().first().map(Profile::key);
        }
        Ok(true)
    }

    /// Resolves a launch-ready offline session (defaults to `"Player"` when empty so launch never blocks).
    pub fn prepare_launch_session(&self) -> LaunchSession {
        if let Some(Profile::Offline(off)) = self.selected() {
            return LaunchSession::Offline {
                name: off.name,
                uuid: off.uuid,
            };
        }
        let name = default_player_name().to_owned();
        LaunchSession::Offline {
            uuid: offline_uuid_hex(&name),
            name,
        }
    }
}

/// Validates a Minecraft offline username (`1..=16` ASCII alphanumeric or `_`).
pub fn valid_offline_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Computes the deterministic v3 Minecraft offline UUID (`OfflinePlayer:<name>`) using `rustxcraft-protocol`.
pub fn offline_uuid_hex(name: &str) -> String {
    let uuid = rustxcraft_protocol::crypto::offline_uuid(name);
    format!("{uuid:032x}")
}

fn write_private_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("tmp");
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    {
        let mut f = opts
            .open(&tmp)
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(data)
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.sync_all()
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
    }
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn manages_and_renames_offline_profiles_and_ignores_legacy_ms_fields() {
        let dir = tempdir().unwrap();
        // Legacy accounts.json containing removed "microsoft" entries loads cleanly.
        fs::write(
            dir.path().join("accounts.json"),
            r#"{"microsoft":[{"uuid":"0123","name":"Legacy"}],"offline":[{"name":"Steve","uuid":"1111"}],"selected_key":"ms:0123"}"#,
        )
        .unwrap();

        let mut catalog = AccountsCatalog::load(dir.path()).unwrap();
        assert_eq!(catalog.selected().unwrap().display_name(), "Steve");

        assert!(catalog.add_offline("bad name!").is_err());
        let off = catalog.add_offline("ChroloOffline").unwrap();
        assert_eq!(off.display_name(), "ChroloOffline");

        let renamed = catalog
            .rename_offline("ChroloOffline", "ChroloWinter")
            .unwrap();
        assert_eq!(renamed.display_name(), "ChroloWinter");
        assert_eq!(renamed.uuid(), offline_uuid_hex("ChroloWinter"));

        catalog.save(dir.path()).unwrap();
        let reloaded = AccountsCatalog::load(dir.path()).unwrap();
        assert_eq!(
            reloaded.prepare_launch_session(),
            LaunchSession::Offline {
                name: "ChroloWinter".into(),
                uuid: offline_uuid_hex("ChroloWinter"),
            }
        );
    }

    #[test]
    fn empty_catalog_defaults_to_player_session() {
        let catalog = AccountsCatalog::default();
        assert_eq!(
            catalog.prepare_launch_session(),
            LaunchSession::Offline {
                name: "Player".into(),
                uuid: offline_uuid_hex("Player"),
            }
        );
    }
}
