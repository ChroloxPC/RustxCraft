//! Profile catalog (`accounts.json`) supporting both authenticated Microsoft accounts
//! and explicit Offline Profiles for single-player, LAN, and offline-mode servers.

use crate::auth::{
    AccountSecrets, AuthEndpoints, AuthenticatedMinecraftProfile, complete_minecraft_login,
    refresh_microsoft_token,
};
use crate::store::{SecretStore, write_private_atomic};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

/// Public metadata for an authenticated Microsoft account (never stores tokens).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrosoftProfile {
    pub uuid: String,
    pub name: String,
    pub skin_url: Option<String>,
    pub cape_url: Option<String>,
}

/// Public metadata for an explicit offline profile (for single-player, LAN, and `online-mode=false` servers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfflineProfile {
    pub name: String,
    pub uuid: String,
}

/// Active player profile selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Profile {
    Microsoft(MicrosoftProfile),
    Offline(OfflineProfile),
}

impl Profile {
    /// Stable selection key (`ms:<uuid>` or `offline:<name>`).
    pub fn key(&self) -> String {
        match self {
            Self::Microsoft(m) => format!("ms:{}", m.uuid),
            Self::Offline(o) => format!("offline:{}", o.name),
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Microsoft(m) => &m.name,
            Self::Offline(o) => &o.name,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        matches!(self, Self::Microsoft(_))
    }
}

/// Session launch handoff passed to `rustxcraft-client`.
/// Offline profiles never carry tokens or claim `"user_type": "msa"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchSession {
    Authenticated {
        name: String,
        uuid: String,
        session_file: PathBuf,
    },
    Offline {
        name: String,
        uuid: String,
    },
}

/// Persisted `accounts.json` metadata catalog (contains zero credentials/tokens).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountsCatalog {
    #[serde(default)]
    pub microsoft: Vec<MicrosoftProfile>,
    #[serde(default)]
    pub offline: Vec<OfflineProfile>,
    pub selected_key: Option<String>,
}

impl AccountsCatalog {
    /// Loads `accounts.json` from `dir`, returning empty default if absent.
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

    /// Lists all configured profiles (Microsoft first, then Offline).
    pub fn profiles(&self) -> Vec<Profile> {
        self.microsoft
            .iter()
            .cloned()
            .map(Profile::Microsoft)
            .chain(self.offline.iter().cloned().map(Profile::Offline))
            .collect()
    }

    /// Returns the currently selected profile, if any.
    pub fn selected(&self) -> Option<Profile> {
        let key = self.selected_key.as_deref()?;
        self.profiles().into_iter().find(|p| p.key() == key)
    }

    /// Inserts or updates an authenticated Microsoft profile + stores its secrets in `store`.
    pub fn upsert_microsoft(
        &mut self,
        store: &dyn SecretStore,
        profile: AuthenticatedMinecraftProfile,
        secrets: &AccountSecrets,
    ) -> Result<Profile, String> {
        let secret_json = serde_json::to_string(secrets).map_err(|e| e.to_string())?;
        store.set(&profile.uuid, &secret_json)?;

        let entry = MicrosoftProfile {
            uuid: profile.uuid.clone(),
            name: profile.name,
            skin_url: profile.skin_url,
            cape_url: profile.cape_url,
        };
        if let Some(existing) = self.microsoft.iter_mut().find(|m| m.uuid == entry.uuid) {
            *existing = entry.clone();
        } else {
            self.microsoft.push(entry.clone());
        }
        let key = format!("ms:{}", entry.uuid);
        self.selected_key = Some(key);
        Ok(Profile::Microsoft(entry))
    }

    /// Adds or selects an explicit Offline Profile.
    pub fn add_offline(&mut self, name: &str) -> Result<Profile, String> {
        let trimmed = name.trim();
        if !valid_offline_name(trimmed) {
            return Err(
                "Offline player name must be 1–16 ASCII letters, digits, or underscores."
                    .to_owned(),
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

    /// Selects an existing profile by key (`ms:<uuid>`, `offline:<name>`, or matching display name).
    pub fn select(&mut self, key_or_name: &str) -> Result<Profile, String> {
        let found = self
            .profiles()
            .into_iter()
            .find(|p| p.key() == key_or_name || p.display_name() == key_or_name)
            .ok_or_else(|| format!("No profile found matching {key_or_name:?}"))?;
        self.selected_key = Some(found.key());
        Ok(found)
    }

    /// Removes a profile (and deletes its stored credentials if Microsoft).
    pub fn remove(&mut self, store: &dyn SecretStore, key_or_name: &str) -> Result<bool, String> {
        let Some(target) = self
            .profiles()
            .into_iter()
            .find(|p| p.key() == key_or_name || p.display_name() == key_or_name)
        else {
            return Ok(false);
        };
        match &target {
            Profile::Microsoft(ms) => {
                store.delete(&ms.uuid)?;
                self.microsoft.retain(|m| m.uuid != ms.uuid);
            }
            Profile::Offline(off) => {
                self.offline.retain(|o| o.name != off.name);
            }
        }
        if self.selected_key.as_deref() == Some(&target.key()) {
            self.selected_key = self.profiles().first().map(Profile::key);
        }
        Ok(true)
    }

    /// Resolves a launch-ready session for the currently selected profile.
    /// Microsoft profiles renew tokens if needed and write a single-use `--session-file`.
    /// Offline profiles explicitly return `LaunchSession::Offline` with zero credentials.
    pub fn prepare_launch_session(
        &mut self,
        ep: &AuthEndpoints,
        client_id: Option<&str>,
        store: &dyn SecretStore,
        sessions_dir: &Path,
    ) -> Result<LaunchSession, String> {
        let selected = self
            .selected()
            .ok_or("No account or offline profile selected.")?;
        match selected {
            Profile::Offline(off) => Ok(LaunchSession::Offline {
                name: off.name,
                uuid: off.uuid,
            }),
            Profile::Microsoft(ms) => {
                let raw = store
                    .get(&ms.uuid)?
                    .ok_or_else(|| format!("{} is signed out. Sign in again.", ms.name))?;
                let mut secrets: AccountSecrets = serde_json::from_str(&raw)
                    .map_err(|_| "Stored account secret is invalid. Sign in again.".to_owned())?;
                if !secrets.owns_minecraft {
                    return Err(format!("{} does not own Minecraft: Java Edition.", ms.name));
                }
                if secrets.needs_renewal() {
                    let cid = client_id.ok_or(
                        "Cannot renew Microsoft token without RUSTXCRAFT_MSA_CLIENT_ID configured.",
                    )?;
                    let renewed_ms = refresh_microsoft_token(ep, cid, &secrets.refresh_token)?;
                    let (renewed_prof, renewed_secrets) =
                        complete_minecraft_login(ep, &renewed_ms)?;
                    if renewed_prof.uuid != ms.uuid {
                        return Err(
                            "Signed-in Microsoft account changed Minecraft profile; sign in again."
                                .to_owned(),
                        );
                    }
                    secrets = renewed_secrets;
                    self.upsert_microsoft(store, renewed_prof, &secrets)?;
                }
                let session_file = write_one_shot_session_file(sessions_dir, &ms, &secrets)?;
                Ok(LaunchSession::Authenticated {
                    name: ms.name,
                    uuid: ms.uuid,
                    session_file,
                })
            }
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

fn write_one_shot_session_file(
    sessions_dir: &Path,
    account: &MicrosoftProfile,
    secrets: &AccountSecrets,
) -> Result<PathBuf, String> {
    let mut rnd = [0u8; 12];
    getrandom::fill(&mut rnd).map_err(|e| format!("Failed generating session filename: {e}"))?;
    let filename: String = rnd.iter().map(|b| format!("{b:02x}")).collect();
    let path = sessions_dir.join(format!("session-{filename}.json"));
    let body = json!({
        "name": account.name,
        "uuid": account.uuid,
        "access_token": secrets.minecraft_token,
        "user_type": "msa",
        "xuid": secrets.xuid,
    });
    write_private_atomic(&path, body.to_string().as_bytes())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::MemorySecretStore;
    use tempfile::tempdir;

    #[test]
    fn manages_offline_and_microsoft_profiles_without_leaking_tokens() {
        let dir = tempdir().unwrap();
        let store = MemorySecretStore::default();
        let mut catalog = AccountsCatalog::default();

        assert!(catalog.add_offline("bad name!").is_err());
        let off = catalog.add_offline("ChroloOffline").unwrap();
        assert!(!off.is_authenticated());

        let ms_prof = AuthenticatedMinecraftProfile {
            uuid: "0123456789abcdef0123456789abcdef".into(),
            name: "ChroloOnline".into(),
            skin_url: None,
            cape_url: None,
            xuid: Some("12345".into()),
        };
        let secrets = AccountSecrets {
            refresh_token: "secret-refresh".into(),
            minecraft_token: "secret-mc-jwt".into(),
            expires_at_unix: u64::MAX / 2,
            owns_minecraft: true,
            xuid: Some("12345".into()),
        };
        catalog.upsert_microsoft(&store, ms_prof, &secrets).unwrap();
        catalog.save(dir.path()).unwrap();

        let disk_catalog = fs::read_to_string(dir.path().join("accounts.json")).unwrap();
        assert!(!disk_catalog.contains("secret-"));

        // Switch back to offline profile and ensure LaunchSession is strictly Offline.
        catalog.select("offline:ChroloOffline").unwrap();
        let session = catalog
            .prepare_launch_session(
                &AuthEndpoints::live(),
                None,
                &store,
                &dir.path().join("sessions"),
            )
            .unwrap();
        assert!(
            matches!(session, LaunchSession::Offline { ref name, .. } if name == "ChroloOffline")
        );

        // Switch to Microsoft profile and ensure one-shot session file is created.
        catalog
            .select("ms:0123456789abcdef0123456789abcdef")
            .unwrap();
        let session = catalog
            .prepare_launch_session(
                &AuthEndpoints::live(),
                None,
                &store,
                &dir.path().join("sessions"),
            )
            .unwrap();
        match session {
            LaunchSession::Authenticated { session_file, .. } => {
                let text = fs::read_to_string(session_file).unwrap();
                assert!(text.contains("\"user_type\":\"msa\""));
            }
            LaunchSession::Offline { .. } => panic!("expected authenticated session"),
        }
    }
}
