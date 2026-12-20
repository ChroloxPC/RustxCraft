//! Offline & cracked player account management for RustxCraft.
//!
//! Microsoft OAuth, Xbox Live, XSTS, and game-ownership gates have been completely removed.
//! Players can freely pick or change any offline username (`1..=16` ASCII `[A-Za-z0-9_]`),
//! play single-player and LAN, and join cracked/offline-mode servers (`online-mode=false`).
pub mod session;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const NOT_CONFIGURED: &str = "Offline mode active: choose any username to play.";
pub const NEEDS_OWNER: &str = "Choose or edit your player username";

/// No Microsoft OAuth client ID is used.
pub fn client_id() -> Option<String> {
    None
}

#[derive(Clone, Debug, Default)]
pub struct Endpoints;

impl Endpoints {
    pub fn live() -> Self {
        Self
    }
}

/// Ephemeral/in-memory secret store trait retained cleanly for internal compatibility.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, value: &str) -> Result<(), String>;
    fn delete(&self, key: &str) -> Result<(), String>;
    fn persistent(&self) -> bool {
        false
    }
}

#[derive(Default)]
pub struct NoopSecretStore;

impl SecretStore for NoopSecretStore {
    fn get(&self, _key: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn set(&self, _key: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }
    fn delete(&self, _key: &str) -> Result<(), String> {
        Ok(())
    }
}

static STORE: OnceLock<NoopSecretStore> = OnceLock::new();

pub fn store() -> &'static dyn SecretStore {
    STORE.get_or_init(NoopSecretStore::default)
}

pub fn keychain() -> &'static dyn SecretStore {
    store()
}

pub fn in_secrets_file(_uuid: &str) -> bool {
    false
}

pub fn no_keychain() -> Option<String> {
    None
}

/// Player profile metadata (name and offline UUID).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub skin: Option<(String, String)>,
    #[serde(default)]
    pub cape: Option<String>,
}

/// Offline profile catalog synchronized with `rustxcraft-accounts`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accounts {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub selected: Option<String>,
}

impl Accounts {
    /// Loads offline profiles from `rustxcraft-accounts/accounts.json` (and ensures at least
    /// a default `"Player"` entry is present when queried for launch).
    pub fn load() -> Self {
        match crate::offline_profiles::list_offline() {
            Ok((offline, active)) => {
                let accounts: Vec<Account> = offline
                    .into_iter()
                    .map(|o| Account {
                        uuid: o.uuid,
                        name: o.name,
                        skin: None,
                        cape: None,
                    })
                    .collect();
                let selected = active
                    .and_then(|name| accounts.iter().find(|a| a.name == name))
                    .or_else(|| accounts.first())
                    .map(|a| a.uuid.clone());
                Self { accounts, selected }
            }
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn save_renewed(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn selected(&self) -> Option<&Account> {
        self.selected
            .as_deref()
            .and_then(|id| self.accounts.iter().find(|a| a.uuid == id))
            .or_else(|| self.accounts.first())
    }

    pub fn find(&self, query: &str) -> Option<&Account> {
        self.accounts
            .iter()
            .find(|a| a.uuid == query || a.name.eq_ignore_ascii_case(query))
    }

    /// Always returns `true` (ownership gate removed; offline/cracked mode enabled).
    pub fn has_owner(&self, _store: &dyn SecretStore) -> bool {
        true
    }

    pub fn play_as(&mut self, uuid_or_name: &str) -> Result<(), String> {
        let name = self
            .find(uuid_or_name)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| uuid_or_name.to_owned());
        let profile = crate::offline_profiles::select_offline(&name)
            .or_else(|_| crate::offline_profiles::add_offline(&name))?;
        self.selected = Some(profile.uuid);
        Ok(())
    }

    pub fn remove(&mut self, _store: &dyn SecretStore, uuid_or_name: &str) -> Result<(), String> {
        let target_name = self
            .find(uuid_or_name)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| uuid_or_name.to_owned());
        let _ = crate::offline_profiles::remove_offline(&target_name)?;
        *self = Self::load();
        Ok(())
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NoOwner {
    pub keyring: Option<String>,
}

impl std::fmt::Display for NoOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Offline mode active")
    }
}

impl NoOwner {
    pub fn in_window(&self) -> String {
        String::new()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Secrets {
    pub minecraft_token: String,
    pub xuid: Option<String>,
    pub owns: bool,
}

#[derive(Debug, Default)]
pub struct Launch {
    pub session: Option<(Account, Secrets)>,
    pub offline: Option<String>,
    pub owner: Option<(Account, Secrets)>,
    pub unsaved: Option<String>,
}

pub fn take_unsaved() -> Option<String> {
    None
}

/// Ownership gate removed: always succeeds immediately for offline/cracked play.
pub fn launch(
    _ep: &Endpoints,
    _client_id: Option<&str>,
    _store: &dyn SecretStore,
    _accounts: &mut Accounts,
) -> Result<Launch, NoOwner> {
    Ok(Launch::default())
}

pub fn launch_for_game(
    ep: &Endpoints,
    client_id: Option<&str>,
    store: &dyn SecretStore,
    accounts: &mut Accounts,
) -> Result<Launch, NoOwner> {
    launch(ep, client_id, store, accounts)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceCode {
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: Duration,
}

#[derive(Clone, Debug)]
pub enum SignInState {
    Starting,
    Working(session::Phase),
    Code(DeviceCode),
    Done(Result<Account, String>),
}

impl PartialEq for SignInState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Starting, Self::Starting) => true,
            (Self::Working(a), Self::Working(b)) => a == b,
            (Self::Code(a), Self::Code(b)) => a == b,
            (Self::Done(Ok(a)), Self::Done(Ok(b))) => a == b,
            (Self::Done(Err(a)), Self::Done(Err(b))) => a == b,
            _ => false,
        }
    }
}

pub struct SignIn {
    state: Mutex<SignInState>,
}

impl SignIn {
    pub fn start() -> Self {
        Self {
            state: Mutex::new(SignInState::Done(Err(NOT_CONFIGURED.into()))),
        }
    }

    pub fn start_for(_account: Account) -> Self {
        Self::start()
    }

    pub fn state(&self) -> SignInState {
        self.state.lock().unwrap().clone()
    }

    pub fn cancel(self) {}
}

pub fn device_code(_ep: &Endpoints, _client_id: &str) -> Result<DeviceCode, String> {
    Err(NOT_CONFIGURED.into())
}

pub fn wait_for_sign_in(
    _ep: &Endpoints,
    _client_id: &str,
    _code: &DeviceCode,
    _cancelled: &dyn Fn() -> bool,
) -> Result<String, String> {
    Err(NOT_CONFIGURED.into())
}

pub fn finish_sign_in(_ep: &Endpoints, _token: String) -> Result<(Account, Secrets), String> {
    Err(NOT_CONFIGURED.into())
}

#[derive(Clone, Debug, Default)]
pub struct GameSession {
    pub file: Option<PathBuf>,
    pub offline: Option<String>,
    pub env: Vec<(&'static str, String)>,
}

pub fn discard_unread_sessions() {}

pub fn session_for_game(_game_home: &Path) -> Result<GameSession, NoOwner> {
    Ok(GameSession::default())
}

pub fn session_for_game_as(_game_home: &Path, _who: &str) -> Result<GameSession, String> {
    Ok(GameSession::default())
}

/// Active player profile for launching Mojang's Minecraft: Java Edition in offline/cracked mode.
pub fn java_player() -> Result<crate::java_launch::Player, String> {
    let name = crate::offline_profiles::active_name();
    let uuid = rustxcraft_accounts::offline_uuid_hex(&name);
    Ok(crate::java_launch::Player {
        name,
        uuid,
        token: "0".to_owned(),
        xuid: String::new(),
    })
}

/// Helper for tests verifying startup timestamps / backoff shapes cleanly.
pub fn offline_player_name_valid(name: &str) -> bool {
    rustxcraft_accounts::valid_offline_name(name)
}

#[allow(dead_code)]
fn _unused_instant(_t: Instant) {}

#[cfg(test)]
mod tests;
