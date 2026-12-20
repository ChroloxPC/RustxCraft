//! RustxCraft Offline & Cracked Player Profiles:
//! - Unlimited offline profiles with arbitrary customizable usernames (`1..=16` ASCII `[A-Za-z0-9_]`).
//! - Deterministic Minecraft v3 offline UUIDs (`OfflinePlayer:<name>`).
//! - Direct play in single-player, LAN, and cracked/offline-mode servers (`online-mode=false`).

pub mod profiles;

pub use profiles::{
    AccountsCatalog, LaunchSession, OfflineProfile, Profile, default_player_name, offline_uuid_hex,
    valid_offline_name,
};
