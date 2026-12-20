//! Offline profile status helpers (Microsoft OAuth / Xbox / XSTS removed).
use super::*;
use std::path::{Path, PathBuf};

/// Public progress phases for profile preparation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Queued,
    Keychain,
    Profile,
    Saving,
    SigningOut,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Preparing player profile…",
            Self::Keychain => "Loading offline profiles…",
            Self::Profile => "Loading offline profile…",
            Self::Saving => "Saving offline profile…",
            Self::SigningOut => "Removing offline profile…",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Ready,
    NeedsRefresh,
    SignInRequired,
    Retry,
    OwnershipRequired,
}

/// Public profile status.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Status {
    pub state: State,
    pub expires_at: Option<u64>,
    pub message: String,
}

impl Status {
    pub fn label(&self) -> &'static str {
        "Offline profile ready"
    }

    pub fn offline_ready(name: &str) -> Self {
        Self {
            state: State::Ready,
            expires_at: None,
            message: format!("Ready to play as {name} (offline / cracked mode)"),
        }
    }
}

pub fn status(_store: &dyn SecretStore, uuid: &str) -> Status {
    status_with_progress(_store, uuid, &|_| {})
}

pub fn status_with_progress(
    _store: &dyn SecretStore,
    uuid: &str,
    on_phase: &impl Fn(Phase),
) -> Status {
    on_phase(Phase::Profile);
    let accounts = Accounts::load();
    let name = accounts
        .find(uuid)
        .map(|a| a.name.as_str())
        .unwrap_or("Player");
    Status::offline_ready(name)
}

pub fn refresh(who: &str) -> Result<Status, String> {
    refresh_with_progress(who, &|_| {})
}

pub fn refresh_with_progress(who: &str, on_phase: &impl Fn(Phase)) -> Result<Status, String> {
    on_phase(Phase::Profile);
    let accounts = Accounts::load();
    let name = accounts
        .find(who)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| crate::offline_profiles::active_name());
    Ok(Status::offline_ready(&name))
}

pub fn renew_for_game(_dir: &Path, _who: &str) -> Result<PathBuf, Status> {
    Err(Status {
        state: State::Ready,
        expires_at: None,
        message: "Offline profiles launch directly with --name without session tokens.".into(),
    })
}

pub fn join_server(_uuid: &str, _server_id: &str) -> Result<(), String> {
    Err("Online-mode Mojang session authentication is disabled in offline/cracked mode.".into())
}
