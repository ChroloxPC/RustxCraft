//! Parallel, resumable, SHA-1-verified atomic file downloader.

use crate::pins::{MojangSources, VersionPins, sha1_file, sha1_hex};
use crate::planner::{DownloadItem, ResourcePlan, TargetPlatform, WantedResources};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Default concurrent file downloads (tuned for thousands of small Mojang asset objects).
pub const DEFAULT_CONCURRENCY: usize = 16;
const MAX_RETRIES: u32 = 5;
const INITIAL_BACKOFF: Duration = Duration::from_millis(500);
const MAX_RETRY_AFTER: Duration = Duration::from_secs(30);

/// Progress snapshot reported while verifying and fetching game resources.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DownloadProgress {
    pub files_done: usize,
    pub files_total: usize,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub bytes_fetched: u64,
    pub current_file: String,
}

/// Configuration for [`Downloader`].
#[derive(Clone, Debug)]
pub struct DownloadConfig {
    pub concurrency: usize,
    pub retries: u32,
    pub initial_backoff: Duration,
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
    pub user_agent: String,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            concurrency: DEFAULT_CONCURRENCY,
            retries: MAX_RETRIES,
            initial_backoff: INITIAL_BACKOFF,
            connect_timeout: Duration::from_secs(15),
            read_timeout: Duration::from_secs(60),
            user_agent: format!("RustxCraft/{}", env!("CARGO_PKG_VERSION")),
        }
    }
}

/// Completed download output paths.
#[derive(Clone, Debug)]
pub struct DownloadedGameFiles {
    pub minecraft_root: PathBuf,
    pub version: String,
    pub version_json: PathBuf,
    pub client_jar: PathBuf,
    pub server_jar: Option<PathBuf>,
    pub files_verified: usize,
    pub bytes_fetched: u64,
}

/// Clean-room HTTP downloader with connection pooling, retries, SHA-1 check, and atomic `.part` writes.
pub struct Downloader {
    config: DownloadConfig,
    agent: ureq::Agent,
}

impl Downloader {
    /// Creates a new downloader with the given configuration.
    pub fn new(config: DownloadConfig) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(config.connect_timeout)
            .timeout_read(config.read_timeout)
            .max_idle_connections_per_host(config.concurrency.clamp(4, 32))
            .user_agent(&config.user_agent)
            .build();
        Self { config, agent }
    }

    /// Returns a shared default downloader instance.
    pub fn shared() -> &'static Self {
        static INSTANCE: OnceLock<Downloader> = OnceLock::new();
        INSTANCE.get_or_init(|| Self::new(DownloadConfig::default()))
    }

    /// Executes the full Mojang bootstrap download: version JSON, asset index, client/server JARs,
    /// libraries/natives, log config, and assets.
    pub fn download_minecraft(
        &self,
        sources: &MojangSources,
        pins: &VersionPins,
        minecraft_root: &Path,
        platform: &TargetPlatform,
        wanted: WantedResources,
        cancel: &AtomicBool,
        progress: &(dyn Fn(DownloadProgress) + Sync),
    ) -> Result<DownloadedGameFiles, String> {
        let v = &pins.version;
        let version_json_path = minecraft_root
            .join("versions")
            .join(v)
            .join(format!("{v}.json"));
        let version_bytes = self.ensure_checked_bytes(
            &pins.primary_manifest_url(sources),
            &version_json_path,
            |hash| pins.accepts_manifest_sha1(hash),
            &format!("{v}.json"),
            cancel,
        )?;
        let version_json: Value =
            serde_json::from_slice(&version_bytes).map_err(|e| format!("Invalid {v}.json: {e}"))?;

        let mut plan =
            ResourcePlan::from_version_json(pins, &version_json, minecraft_root, platform, wanted)?;

        if let (Some(index_path), Some(index_url), Some(index_sha1)) = (
            plan.asset_index_path.clone(),
            plan.asset_index_url.clone(),
            plan.asset_index_sha1.clone(),
        ) {
            let index_bytes = self.ensure_checked_bytes(
                &index_url,
                &index_path,
                |hash| hash.eq_ignore_ascii_case(&index_sha1),
                "asset index",
                cancel,
            )?;
            let index_json: Value = serde_json::from_slice(&index_bytes)
                .map_err(|e| format!("Invalid asset index JSON: {e}"))?;
            plan.append_asset_index(&index_json, minecraft_root, sources)?;
        }

        let total_files = plan.items.len();
        let bytes_fetched = self.fetch_items(plan.items, cancel, progress)?;

        Ok(DownloadedGameFiles {
            minecraft_root: minecraft_root.to_path_buf(),
            version: v.clone(),
            version_json: plan.version_json_path,
            client_jar: plan.client_jar_path,
            server_jar: plan.server_jar_path,
            files_verified: total_files,
            bytes_fetched,
        })
    }

    /// Downloads a batch of items concurrently, skipping files whose existing SHA-1 matches.
    pub fn fetch_items(
        &self,
        items: Vec<DownloadItem>,
        cancel: &AtomicBool,
        progress: &(dyn Fn(DownloadProgress) + Sync),
    ) -> Result<u64, String> {
        let total_files = items.len();
        let total_bytes: u64 = items.iter().filter_map(|i| i.size).sum();
        let state = Arc::new(Mutex::new(DownloadProgress {
            files_total: total_files,
            bytes_total: total_bytes,
            ..DownloadProgress::default()
        }));
        progress(DownloadProgress {
            files_total: total_files,
            bytes_total: total_bytes,
            ..DownloadProgress::default()
        });

        let queue = Mutex::new(items);
        let first_err: Mutex<Option<String>> = Mutex::new(None);
        let stop = AtomicBool::new(false);
        let workers = self.config.concurrency.max(1).min(total_files.max(1));

        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        if stop.load(Ordering::Relaxed) || cancel.load(Ordering::Relaxed) {
                            stop.store(true, Ordering::Relaxed);
                            return;
                        }
                        let item = {
                            let mut guard = queue.lock().unwrap_or_else(|e| e.into_inner());
                            guard.pop()
                        };
                        let Some(item) = item else {
                            return;
                        };
                        match self.ensure_item(&item, cancel) {
                            Ok(fetched_bytes) => {
                                let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                                s.files_done += 1;
                                s.bytes_done += item.size.unwrap_or(fetched_bytes);
                                s.bytes_fetched += fetched_bytes;
                                s.current_file = item.label;
                                progress(s.clone());
                            }
                            Err(err) => {
                                let mut guard = first_err.lock().unwrap_or_else(|e| e.into_inner());
                                if guard.is_none() {
                                    *guard = Some(err);
                                }
                                stop.store(true, Ordering::Relaxed);
                                return;
                            }
                        }
                    }
                });
            }
        });

        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled. Re-run to resume from verified files.".into());
        }
        if let Some(err) = first_err.into_inner().unwrap_or_else(|e| e.into_inner()) {
            return Err(err);
        }
        let final_state = state.lock().unwrap_or_else(|e| e.into_inner());
        Ok(final_state.bytes_fetched)
    }

    fn ensure_checked_bytes(
        &self,
        url: &str,
        dest: &Path,
        accept_sha1: impl Fn(&str) -> bool,
        label: &str,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>, String> {
        if let Ok(existing) = fs::read(dest)
            && accept_sha1(&sha1_hex(&existing))
        {
            return Ok(existing);
        }
        let bytes = self.fetch_bytes_with_retries(url, label, cancel)?;
        let digest = sha1_hex(&bytes);
        if !accept_sha1(&digest) {
            return Err(format!("SHA-1 mismatch for {label}: got {digest}"));
        }
        write_atomic(dest, &bytes)?;
        Ok(bytes)
    }

    fn ensure_item(&self, item: &DownloadItem, cancel: &AtomicBool) -> Result<u64, String> {
        if sha1_file(&item.path).is_some_and(|actual| actual.eq_ignore_ascii_case(&item.sha1)) {
            return Ok(0);
        }
        let data = self.fetch_bytes_with_retries(&item.url, &item.label, cancel)?;
        if let Some(expected_size) = item.size
            && data.len() as u64 != expected_size
        {
            return Err(format!(
                "Size mismatch for {}: expected {expected_size} bytes, got {}",
                item.label,
                data.len()
            ));
        }
        let actual_sha1 = sha1_hex(&data);
        if !actual_sha1.eq_ignore_ascii_case(&item.sha1) {
            return Err(format!(
                "SHA-1 mismatch for {}: expected {}, got {actual_sha1}",
                item.label, item.sha1
            ));
        }
        write_atomic(&item.path, &data)?;
        Ok(data.len() as u64)
    }

    fn fetch_bytes_with_retries(
        &self,
        url: &str,
        label: &str,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>, String> {
        let mut backoff = self.config.initial_backoff;
        let attempts = self.config.retries + 1;
        for attempt in 1..=attempts {
            if cancel.load(Ordering::Relaxed) {
                return Err("Download cancelled.".into());
            }
            match self.fetch_once(url, label, cancel) {
                Ok(bytes) => return Ok(bytes),
                Err(FetchError::Permanent(msg)) => return Err(msg),
                Err(FetchError::Retryable {
                    message,
                    retry_after,
                }) => {
                    if attempt == attempts {
                        return Err(message);
                    }
                    let delay = retry_after.unwrap_or(backoff).min(MAX_RETRY_AFTER);
                    sleep_cancellable(delay, cancel)?;
                    backoff = backoff.saturating_mul(2);
                }
            }
        }
        unreachable!("loop always returns on final attempt")
    }

    fn fetch_once(
        &self,
        url: &str,
        label: &str,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>, FetchError> {
        let response = match self.agent.get(url).call() {
            Ok(resp) => resp,
            Err(ureq::Error::Status(code, resp)) => {
                let retry_after = resp
                    .header("Retry-After")
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .map(Duration::from_secs);
                let msg = format!("Server returned HTTP {code} for {label}");
                if is_retryable_status(code) {
                    return Err(FetchError::Retryable {
                        message: msg,
                        retry_after,
                    });
                }
                return Err(FetchError::Permanent(msg));
            }
            Err(ureq::Error::Transport(t)) => {
                return Err(FetchError::Retryable {
                    message: format!("Network error downloading {label}: {t}"),
                    retry_after: None,
                });
            }
        };

        let mut reader = response.into_reader();
        let mut out = Vec::new();
        let mut buf = [0u8; 32 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(FetchError::Permanent("Download cancelled.".into()));
            }
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(e) => {
                    return Err(FetchError::Retryable {
                        message: format!("Stream interrupted for {label}: {e}"),
                        retry_after: None,
                    });
                }
            }
        }
        Ok(out)
    }
}

enum FetchError {
    Retryable {
        message: String,
        retry_after: Option<Duration>,
    },
    Permanent(String),
}

fn is_retryable_status(code: u16) -> bool {
    code >= 500 || matches!(code, 403 | 408 | 429)
}

fn sleep_cancellable(duration: Duration, cancel: &AtomicBool) -> Result<(), String> {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled.".into());
        }
        std::thread::sleep(
            Duration::from_millis(25).min(deadline.saturating_duration_since(Instant::now())),
        );
    }
    Ok(())
}

/// Writes `bytes` to `dest` via a sibling `.part` file, fsyncing before atomic replace.
pub fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut part = dest.as_os_str().to_owned();
    part.push(".part");
    let part_path = PathBuf::from(part);
    {
        let mut file =
            File::create(&part_path).map_err(|e| format!("{}: {e}", part_path.display()))?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| format!("{}: {e}", part_path.display()))?;
    }
    if let Err(err) = fs::rename(&part_path, dest) {
        #[cfg(target_os = "windows")]
        if dest.exists() {
            let _ = fs::remove_file(dest);
            if fs::rename(&part_path, dest).is_ok() {
                return Ok(());
            }
        }
        let _ = fs::remove_file(&part_path);
        return Err(format!("{}: {err}", dest.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicUsize;
    use tempfile::tempdir;

    #[test]
    fn downloads_with_retry_skips_valid_cache_and_verifies_sha1() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let payload_a = b"hello rustxcraft client";
        let payload_b = b"hello rustxcraft server";
        let sha_a = sha1_hex(payload_a);
        let sha_b = sha1_hex(payload_b);

        let hits_a = Arc::new(AtomicUsize::new(0));
        let hits_b = Arc::new(AtomicUsize::new(0));
        let hits_a_srv = Arc::clone(&hits_a);
        let hits_b_srv = Arc::clone(&hits_b);

        let server = std::thread::spawn(move || {
            for stream in listener.incoming().take(3) {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let mut hdr_line = String::new();
                while reader.read_line(&mut hdr_line).unwrap_or(0) > 0 {
                    if hdr_line == "\r\n" || hdr_line == "\n" {
                        break;
                    }
                    hdr_line.clear();
                }
                if line.contains("/a.jar") {
                    let count = hits_a_srv.fetch_add(1, Ordering::SeqCst);
                    if count == 0 {
                        let _ = stream.write_all(
                            b"HTTP/1.1 503 Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    } else {
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            payload_a.len()
                        );
                        let _ = stream.write_all(hdr.as_bytes());
                        let _ = stream.write_all(payload_a);
                    }
                } else if line.contains("/b.jar") {
                    hits_b_srv.fetch_add(1, Ordering::SeqCst);
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload_b.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(payload_b);
                }
                let _ = stream.flush();
                let _ = stream.shutdown(std::net::Shutdown::Write);
            }
        });

        let dir = tempdir().unwrap();
        let cached_b = dir.path().join("b.jar");
        fs::write(&cached_b, payload_b).unwrap();

        let dl = Downloader::new(DownloadConfig {
            concurrency: 2,
            retries: 2,
            initial_backoff: Duration::from_millis(10),
            ..DownloadConfig::default()
        });
        let cancel = AtomicBool::new(false);
        let items = vec![
            DownloadItem {
                url: format!("http://{addr}/a.jar"),
                path: dir.path().join("a.jar"),
                sha1: sha_a,
                size: Some(payload_a.len() as u64),
                label: "a.jar".into(),
            },
            DownloadItem {
                url: format!("http://{addr}/b.jar"),
                path: cached_b.clone(),
                sha1: sha_b,
                size: Some(payload_b.len() as u64),
                label: "b.jar".into(),
            },
        ];

        let fetched = dl.fetch_items(items.clone(), &cancel, &|_| {}).unwrap();
        assert_eq!(fetched, payload_a.len() as u64);
        assert_eq!(hits_a.load(Ordering::SeqCst), 2);
        assert_eq!(hits_b.load(Ordering::SeqCst), 0);
        assert_eq!(fs::read(dir.path().join("a.jar")).unwrap(), payload_a);

        // Send one final dummy request to unblock accept if needed, or join if 3 requests not reached.
        let _ = std::net::TcpStream::connect(addr);
        let _ = server.join();
    }
}
