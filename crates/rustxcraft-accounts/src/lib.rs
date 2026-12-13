//! RustxCraft Account & Profile Architecture:
//! - Microsoft OAuth 2.0 device-code sign-in with mandatory ownership verification (`entitlements/mcstore`).
//! - Windows Credential Manager chunked secret storage + encrypted file fallback.
//! - Explicit Offline Profiles for single-player, LAN, and legitimately offline-mode servers.

pub mod auth;
pub mod profiles;
pub mod store;

pub use auth::{
    AccountSecrets, AuthEndpoints, AuthenticatedMinecraftProfile, DeviceCodePrompt,
    DevicePollResult, MicrosoftTokens, complete_minecraft_login, configured_client_id,
    poll_device_code, refresh_microsoft_token, request_device_code,
};
pub use profiles::{
    AccountsCatalog, LaunchSession, MicrosoftProfile, OfflineProfile, Profile, offline_uuid_hex,
    valid_offline_name,
};
pub use store::{
    ChunkedCredentialStore, CredentialBackend, EncryptedFileStore, MemorySecretStore, SERVICE_NAME,
    SecretStore, WINDOWS_CHUNK_BYTES, default_secret_store,
};
