//! Windows-first path resolution for RustxCraft data, caches, and official/third-party Minecraft installs.

use std::path::{Path, PathBuf};

/// Resolved RustxCraft directory layout for the host or Windows conventions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustxCraftPaths {
    /// Roaming application data (`%APPDATA%\RustxCraft` on Windows; `~/.local/share/rustxcraft` on Unix).
    pub data_dir: PathBuf,
    /// Local machine cache (`%LOCALAPPDATA%\RustxCraft` on Windows; `~/.cache/rustxcraft` on Unix).
    pub cache_dir: PathBuf,
    /// Local downloaded Mojang game files (`<data_dir>/minecraft`).
    pub minecraft_dir: PathBuf,
    /// Prepared engine resources (`<data_dir>/resources/<version>`).
    pub resources_dir: PathBuf,
    /// Staging workspace for atomic preparation (`<cache_dir>/prepare-staging`).
    pub staging_dir: PathBuf,
    /// Temporary Java runtime install folder (`<cache_dir>/temp-java`).
    pub temp_java_dir: PathBuf,
    /// Accounts metadata & fallback encrypted store (`<data_dir>/accounts`).
    pub accounts_dir: PathBuf,
    /// Instance / saves / packs root (`<data_dir>/game`).
    pub game_dir: PathBuf,
}

impl RustxCraftPaths {
    /// Resolves paths from standard environment variables (`RUSTXCRAFT_HOME` and `RUSTXCRAFT_CACHE` overrides supported).
    pub fn resolve() -> Self {
        let (default_data_base, default_cache_base) = platform_base_dirs();
        let data_dir = std::env::var_os("RUSTXCRAFT_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| default_data_base.join("RustxCraft"));
        let cache_dir = std::env::var_os("RUSTXCRAFT_CACHE")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                if std::env::var_os("RUSTXCRAFT_HOME").is_some_and(|v| !v.is_empty()) {
                    data_dir.clone()
                } else {
                    default_cache_base.join("RustxCraft")
                }
            });
        Self::from_roots(data_dir, cache_dir)
    }

    /// Constructs paths anchored at explicit roaming data and local cache roots.
    pub fn from_roots(data_dir: PathBuf, cache_dir: PathBuf) -> Self {
        Self {
            minecraft_dir: data_dir.join("minecraft"),
            resources_dir: data_dir.join("resources"),
            accounts_dir: data_dir.join("accounts"),
            game_dir: data_dir.join("game"),
            staging_dir: cache_dir.join("prepare-staging"),
            temp_java_dir: cache_dir.join("temp-java"),
            data_dir,
            cache_dir,
        }
    }

    /// Returns the prepared resources path for a specific Minecraft version (e.g. `"26.3"`).
    pub fn version_resources(&self, version: &str) -> PathBuf {
        self.resources_dir.join(version)
    }

    /// Discovers existing Minecraft installations (Official Launcher, Store Launcher, Prism, MultiMC, Modrinth, ATLauncher, GDLauncher, Dawn).
    pub fn discover_existing_minecraft_dirs(&self) -> Vec<(&'static str, PathBuf)> {
        let mut found = Vec::new();
        let (roaming, local) = platform_base_dirs();
        let home = user_home_dir();

        if cfg!(target_os = "windows") {
            found.push(("Official Minecraft Launcher", roaming.join(".minecraft")));
            found.push((
                "Microsoft Store Minecraft Launcher",
                local.join(r"Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local"),
            ));
            found.push(("Prism Launcher", roaming.join("PrismLauncher")));
            found.push(("Modrinth App", roaming.join("ModrinthApp")));
            found.push(("ATLauncher", roaming.join("ATLauncher")));
            found.push(("Dawn Client", roaming.join(".dawn")));
        } else {
            found.push(("Official Minecraft Launcher", home.join(".minecraft")));
            found.push(("Prism Launcher", roaming.join("PrismLauncher")));
            found.push(("MultiMC", roaming.join("multimc")));
            found.push(("Modrinth App", roaming.join("ModrinthApp")));
            found.push(("ATLauncher", roaming.join("atlauncher")));
            found.push(("Dawn Client", home.join(".dawn")));
        }
        found.push(("GDLauncher", roaming.join("gdlauncher_carbon")));
        found.push(("RustxCraft Local", self.minecraft_dir.clone()));
        found
    }

    /// Checks whether a Windows path approaches the legacy MAX_PATH (260) boundary.
    pub fn is_long_windows_path(path: &Path) -> bool {
        path.as_os_str().len() >= 240
    }
}

fn user_home_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let keys = ["USERPROFILE", "HOME"];
    #[cfg(not(target_os = "windows"))]
    let keys = ["HOME", "USERPROFILE"];

    for key in keys {
        if let Some(val) = std::env::var_os(key).filter(|v| !v.is_empty()) {
            return PathBuf::from(val);
        }
    }
    PathBuf::from(".")
}

fn platform_base_dirs() -> (PathBuf, PathBuf) {
    if cfg!(target_os = "windows") {
        let home = user_home_dir();
        let roaming = std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"));
        let local = std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        (roaming, local)
    } else {
        let home = user_home_dir();
        let data = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"));
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"));
        (data, cache)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_consistent_roots() {
        let paths = RustxCraftPaths::from_roots(
            PathBuf::from("C:/Users/Chrolo/AppData/Roaming/RustxCraft"),
            PathBuf::from("C:/Users/Chrolo/AppData/Local/RustxCraft"),
        );
        assert!(paths.version_resources("26.3").ends_with("resources/26.3"));
        assert!(paths.temp_java_dir.ends_with("temp-java"));
        assert!(paths.accounts_dir.ends_with("accounts"));
    }
}
