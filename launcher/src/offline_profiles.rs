//! RustxCraft offline & cracked profile management backed by `rustxcraft-accounts`.
//!
//! Offline profiles allow arbitrary customizable usernames (`1..=16` ASCII `[A-Za-z0-9_]`),
//! deterministic v3 offline UUIDs, and direct play in single-player, LAN, and offline-mode
//! (`online-mode=false`) servers without Microsoft authentication.

use rustxcraft_accounts::{AccountsCatalog, OfflineProfile, Profile};
use std::path::PathBuf;

fn accounts_dir() -> PathBuf {
    crate::backend::data_dir().join("rustxcraft-accounts")
}

/// Loads the RustxCraft offline profile catalog.
pub fn load() -> Result<AccountsCatalog, String> {
    AccountsCatalog::load(&accounts_dir())
}

/// Returns the currently selected offline profile name, if configured.
pub fn active_offline_name() -> Option<String> {
    let catalog = load().ok()?;
    catalog.selected().map(|p| p.display_name().to_owned())
}

/// Returns the active player username (defaulting to `"Player"` if no profile exists yet).
pub fn active_name() -> String {
    active_offline_name().unwrap_or_else(|| rustxcraft_accounts::default_player_name().to_owned())
}

/// Lists all saved offline profiles and the currently active name.
pub fn list_offline() -> Result<(Vec<OfflineProfile>, Option<String>), String> {
    let catalog = load()?;
    let active = catalog.selected().map(|p| p.display_name().to_owned());
    Ok((catalog.offline, active))
}

/// Adds and selects an offline profile (validating `1..=16` ASCII alphanumeric/`_`).
pub fn add_offline(name: &str) -> Result<OfflineProfile, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let profile = catalog.add_offline(name)?;
    catalog.save(&dir)?;
    match profile {
        Profile::Offline(o) => Ok(o),
    }
}

/// Updates the currently active offline username (or creates one if none exists yet).
pub fn set_username(name: &str) -> Result<OfflineProfile, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let profile = catalog.set_active_username(name)?;
    catalog.save(&dir)?;
    match profile {
        Profile::Offline(o) => Ok(o),
    }
}

/// Renames an existing offline profile from `old_name` to `new_name`.
pub fn rename_offline(old_name: &str, new_name: &str) -> Result<OfflineProfile, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let profile = catalog.rename_offline(old_name, new_name)?;
    catalog.save(&dir)?;
    match profile {
        Profile::Offline(o) => Ok(o),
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
    }
}

/// Clears any active offline profile selection.
pub fn clear_active_offline() {
    let dir = accounts_dir();
    if let Ok(mut catalog) = AccountsCatalog::load(&dir) {
        catalog.selected_key = None;
        let _ = catalog.save(&dir);
    }
}

/// Removes an offline profile by name.
pub fn remove_offline(name: &str) -> Result<bool, String> {
    let dir = accounts_dir();
    let mut catalog = AccountsCatalog::load(&dir)?;
    let key = format!("offline:{}", name.trim());
    let removed = catalog.remove(&key)?;
    catalog.save(&dir)?;
    Ok(removed)
}
