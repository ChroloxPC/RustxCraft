//! Secure secret storage: Windows Credential Manager (with 2560-byte chunking),
//! ChaCha20-Poly1305 encrypted file fallback, and in-memory test store.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Keychain / Credential Manager service identifier for RustxCraft.
pub const SERVICE_NAME: &str = "dev.rustxcraft.launcher";
/// Safe chunk size well below Windows Credential Manager's 2560-byte per-credential cap.
pub const WINDOWS_CHUNK_BYTES: usize = 2000;

/// Abstract secret store for Microsoft refresh/access tokens and ownership state.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, secret: &str) -> Result<(), String>;
    fn delete(&self, key: &str) -> Result<(), String>;
    fn is_persistent(&self) -> bool;
}

/// Ephemeral in-memory store for tests and non-persistent sessions.
#[derive(Default)]
pub struct MemorySecretStore {
    entries: Mutex<HashMap<String, String>>,
}

impl SecretStore for MemorySecretStore {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self
            .entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
            .cloned())
    }

    fn set(&self, key: &str, secret: &str) -> Result<(), String> {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key.to_owned(), secret.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(key);
        Ok(())
    }

    fn is_persistent(&self) -> bool {
        false
    }
}

/// Low-level key/value credential backend (abstracted so chunking is unit-tested on all OSes).
pub trait CredentialBackend: Send + Sync {
    fn read_raw(&self, target: &str) -> Result<Option<String>, String>;
    fn write_raw(&self, target: &str, value: &str) -> Result<(), String>;
    fn delete_raw(&self, target: &str) -> Result<bool, String>;
}

/// Splits secrets exceeding [`WINDOWS_CHUNK_BYTES`] across `<service>/<key>`, `<service>/<key>.1`, etc.
pub struct ChunkedCredentialStore<B: CredentialBackend> {
    service: String,
    chunk_bytes: usize,
    backend: B,
}

impl<B: CredentialBackend> ChunkedCredentialStore<B> {
    pub fn new(service: impl Into<String>, chunk_bytes: usize, backend: B) -> Self {
        Self {
            service: service.into(),
            chunk_bytes: chunk_bytes.max(64),
            backend,
        }
    }

    fn target_name(&self, key: &str, index: usize) -> String {
        if index == 0 {
            format!("{}/{key}", self.service)
        } else {
            format!("{}/{key}.{index}", self.service)
        }
    }

    fn split_chunks(secret: &str, max_bytes: usize) -> Vec<&str> {
        if secret.is_empty() {
            return vec![""];
        }
        let mut chunks = Vec::new();
        let mut start = 0;
        while start < secret.len() {
            let mut end = (start + max_bytes).min(secret.len());
            while end > start && !secret.is_char_boundary(end) {
                end -= 1;
            }
            if end == start {
                // Single UTF-8 char wider than max_bytes fallback.
                end = secret[start..]
                    .char_indices()
                    .nth(1)
                    .map_or(secret.len(), |(off, _)| start + off);
            }
            chunks.push(&secret[start..end]);
            start = end;
        }
        chunks
    }
}

impl<B: CredentialBackend> SecretStore for ChunkedCredentialStore<B> {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let Some(first) = self.backend.read_raw(&self.target_name(key, 0))? else {
            return Ok(None);
        };
        let mut combined = first;
        let mut index = 1;
        while let Some(piece) = self.backend.read_raw(&self.target_name(key, index))? {
            combined.push_str(&piece);
            index += 1;
        }
        Ok(Some(combined))
    }

    fn set(&self, key: &str, secret: &str) -> Result<(), String> {
        let chunks = Self::split_chunks(secret, self.chunk_bytes);
        for (idx, chunk) in chunks.iter().enumerate() {
            self.backend.write_raw(&self.target_name(key, idx), chunk)?;
        }
        // Clean any leftover tail pieces from a previously longer secret.
        let mut tail = chunks.len();
        while self.backend.delete_raw(&self.target_name(key, tail))? {
            tail += 1;
        }
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        let mut index = 0;
        while self.backend.delete_raw(&self.target_name(key, index))? {
            index += 1;
        }
        Ok(())
    }

    fn is_persistent(&self) -> bool {
        true
    }
}

/// Native Windows Credential Manager backend using `CredReadW` / `CredWriteW` / `CredDeleteW`.
#[cfg(target_os = "windows")]
pub struct WindowsCredentialBackend;

#[cfg(target_os = "windows")]
impl WindowsCredentialBackend {
    pub fn store() -> ChunkedCredentialStore<Self> {
        ChunkedCredentialStore::new(SERVICE_NAME, WINDOWS_CHUNK_BYTES, Self)
    }
}

#[cfg(target_os = "windows")]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
impl CredentialBackend for WindowsCredentialBackend {
    fn read_raw(&self, target: &str) -> Result<Option<String>, String> {
        use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
        use windows_sys::Win32::Security::Credentials::{
            CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW,
        };

        let wide_target = to_wide(target);
        let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();
        let ok = unsafe { CredReadW(wide_target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                return Ok(None);
            }
            return Err(format!(
                "Windows Credential Manager read failed (Win32 error {err})"
            ));
        }
        let result = unsafe {
            let cred = &*cred_ptr;
            if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
                Ok(Some(String::new()))
            } else {
                let bytes = std::slice::from_raw_parts(
                    cred.CredentialBlob,
                    cred.CredentialBlobSize as usize,
                );
                String::from_utf8(bytes.to_vec())
                    .map(Some)
                    .map_err(|_| "Stored Windows credential is not valid UTF-8".to_owned())
            }
        };
        unsafe { CredFree(cred_ptr.cast()) };
        result
    }

    fn write_raw(&self, target: &str, value: &str) -> Result<(), String> {
        use windows_sys::Win32::Foundation::{ERROR_NOT_ENOUGH_MEMORY, GetLastError};
        use windows_sys::Win32::Security::Credentials::{
            CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW,
        };

        let mut wide_target = to_wide(target);
        let mut wide_user = to_wide("rustxcraft");
        let bytes = value.as_bytes();
        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: wide_target.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: Default::default(),
            CredentialBlobSize: u32::try_from(bytes.len())
                .map_err(|_| "Credential chunk exceeds u32 size".to_owned())?,
            CredentialBlob: bytes.as_ptr().cast_mut(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: wide_user.as_mut_ptr(),
        };
        let ok = unsafe { CredWriteW(&cred, 0) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_ENOUGH_MEMORY {
                return Err(
                    "Windows Credential Manager is full (ERROR_NOT_ENOUGH_MEMORY). Remove unused entries in Windows Credentials (`cmdkey /list`) and try again."
                        .to_owned(),
                );
            }
            return Err(format!(
                "Windows Credential Manager write failed (Win32 error {err})"
            ));
        }
        Ok(())
    }

    fn delete_raw(&self, target: &str) -> Result<bool, String> {
        use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
        use windows_sys::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CredDeleteW};

        let wide_target = to_wide(target);
        let ok = unsafe { CredDeleteW(wide_target.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                return Ok(false);
            }
            return Err(format!(
                "Windows Credential Manager delete failed (Win32 error {err})"
            ));
        }
        Ok(true)
    }
}

/// Encrypted file-backed secret store (ChaCha20-Poly1305) used on non-Windows or headless hosts.
pub struct EncryptedFileStore {
    secrets_path: PathBuf,
    key_path: PathBuf,
    lock: Mutex<()>,
}

#[derive(Default, Serialize, Deserialize)]
struct SealedMap {
    entries: HashMap<String, SealedEntry>,
}

#[derive(Serialize, Deserialize)]
struct SealedEntry {
    nonce: [u8; 12],
    ciphertext: Vec<u8>,
}

impl EncryptedFileStore {
    pub fn new(dir: &Path) -> Self {
        Self {
            secrets_path: dir.join("account-secrets.enc.json"),
            key_path: dir.join("account-secrets.key"),
            lock: Mutex::new(()),
        }
    }

    fn load_or_create_key(&self) -> Result<[u8; 32], String> {
        if let Ok(bytes) = fs::read(&self.key_path)
            && bytes.len() == 32
        {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            return Ok(key);
        }
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).map_err(|e| format!("Failed generating key randomness: {e}"))?;
        write_private_atomic(&self.key_path, &key)?;
        Ok(key)
    }

    fn load_map(&self) -> Result<SealedMap, String> {
        match fs::read_to_string(&self.secrets_path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| format!("Corrupt encrypted secrets file: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(SealedMap::default()),
            Err(e) => Err(format!("{}: {e}", self.secrets_path.display())),
        }
    }

    fn save_map(&self, map: &SealedMap) -> Result<(), String> {
        let json = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
        write_private_atomic(&self.secrets_path, json.as_bytes())
    }
}

impl SecretStore for EncryptedFileStore {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let map = self.load_map()?;
        let Some(entry) = map.entries.get(key) else {
            return Ok(None);
        };
        let raw_key = self.load_or_create_key()?;
        let cipher = ChaCha20Poly1305::new_from_slice(&raw_key).map_err(|e| e.to_string())?;
        let plain = cipher
            .decrypt(Nonce::from_slice(&entry.nonce), entry.ciphertext.as_slice())
            .map_err(|_| "Failed decrypting stored account secret".to_owned())?;
        String::from_utf8(plain)
            .map(Some)
            .map_err(|_| "Decrypted secret is not UTF-8".to_owned())
    }

    fn set(&self, key: &str, secret: &str) -> Result<(), String> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let raw_key = self.load_or_create_key()?;
        let cipher = ChaCha20Poly1305::new_from_slice(&raw_key).map_err(|e| e.to_string())?;
        let mut nonce = [0u8; 12];
        getrandom::fill(&mut nonce).map_err(|e| format!("Failed generating nonce: {e}"))?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), secret.as_bytes())
            .map_err(|_| "Failed encrypting account secret".to_owned())?;
        let mut map = self.load_map()?;
        map.entries
            .insert(key.to_owned(), SealedEntry { nonce, ciphertext });
        self.save_map(&map)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut map = self.load_map()?;
        if map.entries.remove(key).is_some() {
            self.save_map(&map)?;
        }
        Ok(())
    }

    fn is_persistent(&self) -> bool {
        true
    }
}

/// Returns the platform's default persistent [`SecretStore`] (`WindowsCredentialBackend` on Windows,
/// [`EncryptedFileStore`] otherwise).
pub fn default_secret_store(accounts_dir: &Path) -> Box<dyn SecretStore> {
    #[cfg(target_os = "windows")]
    {
        let _ = accounts_dir;
        Box::new(WindowsCredentialBackend::store())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Box::new(EncryptedFileStore::new(accounts_dir))
    }
}

pub(crate) fn write_private_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part_path = PathBuf::from(part);
    {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts
            .open(&part_path)
            .map_err(|e| format!("{}: {e}", part_path.display()))?;
        file.write_all(data)
            .and_then(|()| file.sync_all())
            .map_err(|e| format!("{}: {e}", part_path.display()))?;
    }
    fs::rename(&part_path, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[derive(Default)]
    struct MockCredBackend {
        map: Mutex<HashMap<String, String>>,
    }

    impl CredentialBackend for MockCredBackend {
        fn read_raw(&self, target: &str) -> Result<Option<String>, String> {
            Ok(self.map.lock().unwrap().get(target).cloned())
        }
        fn write_raw(&self, target: &str, value: &str) -> Result<(), String> {
            assert!(value.len() <= 80, "chunk exceeded limit");
            self.map
                .lock()
                .unwrap()
                .insert(target.to_owned(), value.to_owned());
            Ok(())
        }
        fn delete_raw(&self, target: &str) -> Result<bool, String> {
            Ok(self.map.lock().unwrap().remove(target).is_some())
        }
    }

    #[test]
    fn chunked_credential_store_splits_updates_and_cleans_tail() {
        let store = ChunkedCredentialStore::new(SERVICE_NAME, 80, MockCredBackend::default());
        let long_secret = "x".repeat(250);
        store.set("uuid-1", &long_secret).unwrap();
        assert_eq!(
            store.get("uuid-1").unwrap().as_deref(),
            Some(long_secret.as_str())
        );
        assert!(
            store
                .backend
                .read_raw("dev.rustxcraft.launcher/uuid-1.3")
                .unwrap()
                .is_some()
        );

        // Overwriting with shorter secret deletes stale tail pieces.
        store.set("uuid-1", "short").unwrap();
        assert_eq!(store.get("uuid-1").unwrap().as_deref(), Some("short"));
        assert!(
            store
                .backend
                .read_raw("dev.rustxcraft.launcher/uuid-1.1")
                .unwrap()
                .is_none()
        );

        store.delete("uuid-1").unwrap();
        assert!(store.get("uuid-1").unwrap().is_none());
    }

    #[test]
    fn encrypted_file_store_seals_and_roundtrips() {
        let dir = tempdir().unwrap();
        let store = EncryptedFileStore::new(dir.path());
        store.set("acc-1", "super-secret-refresh-token").unwrap();
        let disk_text = fs::read_to_string(dir.path().join("account-secrets.enc.json")).unwrap();
        assert!(!disk_text.contains("super-secret-refresh-token"));
        assert_eq!(
            store.get("acc-1").unwrap().as_deref(),
            Some("super-secret-refresh-token")
        );
        store.delete("acc-1").unwrap();
        assert!(store.get("acc-1").unwrap().is_none());
    }
}
