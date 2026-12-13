//! RustxCraft offline profile management backed by `rustxcraft-accounts`.
//!
//! Offline profiles allow single-player, LAN, and legitimately `online-mode=false`
//! multiplayer sessions via `--name <username>` without pretending to hold a
//! Microsoft-authenticated session (`--session-file`).

use rustxcraft_accounts::{AccountsCatalog, OfflineProfile, Profile};
use std::path::PathBuf;

fn accounts_dir() -> PathBuf {
    crate::backend::data_dir().join("rustxcraft-accounts")
}

/// Loads the RustxCraft offline/multi-profile catalog.
pub fn load() -> Result<AccountsCatalog, String> {
    AccountsCatalog::load(&accounts_dir())
}

/// Returns the currently selected offline profile name, if an offline profile is active.
pub fn active_offline_name() -> Option<String> {
    let catalog = load().ok()?;
    match catalog.selected()? {
        Profile::Offline(profile) => Some(profile.name),
        Profile::Microsoft(_) => None,
    }
}

/// Lists all saved offline profiles.
pub fn list_offline() -> Result<(Vec<OfflineProfile>, Option<String>), String> {
    let catalog = load()?;
    let active = match catalog.selected() {
        Some(Profile::Offline(o)) => Some(o.name),
        _ => None,
    };
    Ok((catalog.offline, active))
}

/// Adds and selects an offline profile (validating 1..=16 ASCII alphanumeric/`_`).
pub fn add_offline(name: &str) -> Result<OfflineProfile, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let profile = catalog.add_offline(name)?;
    catalog.save(&dir)?;
    match profile {
        Profile::Offline(o) => Ok(o),
        Profile::Microsoft(_) => unreachable!(),
    }
}

/// Selects an existing offline profile by name.
pub fn select_offline(name: &str) -> Result<OfflineProfile, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let key = format!("offline:{}", name.trim());
    let profile = catalog.select(&key)?;
    catalog.save(&dir)?;
    match profile {
        Profile::Offline(o) => Ok(o),
        Profile::Microsoft(_) => unreachable!(),
    }
}

/// Clears any active offline profile selection (e.g. when selecting or signing in with Microsoft).
pub fn clear_active_offline() {
    let dir = accounts_dir();
    if let Ok(mut catalog) = AccountsCatalog::load(&dir) {
        if catalog
            .selected_key
            .as_deref()
            .is_some_and(|k| k.starts_with("offline:"))
        {
            catalog.selected_key = None;
            let _ = catalog.save(&dir);
        }
    }
}

/// Removes an offline profile by name.
pub fn remove_offline(name: &str) -> Result<bool, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let store = rustxcraft_accounts::MemorySecretStore::default();
    let key = format!("offline:{}", name.trim());
    let removed = catalog.remove(&store, &key)?;
    catalog.save(&dir)?;
    Ok(removed)
}
