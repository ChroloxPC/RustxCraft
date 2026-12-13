/// The release assets of each system Kurizon ships for: (OS, architecture, the game, the launcher).
/// game-build.yml builds the game's, nightly-build.yml signs and publishes them, and launcher.yml
/// builds the launcher's (`platform_assets_are_published`).
pub const PLATFORMS: [(&str, &str, &str, &str); 5] = [
    (
        "linux",
        "x86_64",
        "kurizon-linux-x86_64.tar.gz",
        "kurizon-launcher-linux-x86_64.tar.gz",
    ),
    (
        "macos",
        "aarch64",
        "kurizon-macos-arm64.zip",
        "kurizon-launcher-macos-arm64.zip",
    ),
    // Intel Macs (arismoko/kurizon#1161).
    (
        "macos",
        "x86_64",
        "kurizon-macos-x64.zip",
        "kurizon-launcher-macos-x64.zip",
    ),
    (
        "windows",
        "x86_64",
        "kurizon-windows-x64.zip",
        "kurizon-launcher-windows-x64.zip",
    ),
    (
        "windows",
        "aarch64",
        "kurizon-windows-arm64.zip",
        "kurizon-launcher-windows-arm64.zip",
    ),
];
