/// The release assets of each system RustxCraft ships for: (OS, architecture, the game, the launcher).
/// game-build.yml builds the game's, nightly-build.yml signs and publishes them, and launcher.yml
/// builds the launcher's (`platform_assets_are_published`).
pub const PLATFORMS: [(&str, &str, &str, &str); 5] = [
    (
        "linux",
        "x86_64",
        "rustxcraft-linux-x86_64.tar.gz",
        "rustxcraft-launcher-linux-x86_64.tar.gz",
    ),
    (
        "macos",
        "aarch64",
        "rustxcraft-macos-arm64.zip",
        "rustxcraft-launcher-macos-arm64.zip",
    ),
    // Intel Macs (arismoko/rustxcraft#1161).
    (
        "macos",
        "x86_64",
        "rustxcraft-macos-x64.zip",
        "rustxcraft-launcher-macos-x64.zip",
    ),
    (
        "windows",
        "x86_64",
        "rustxcraft-windows-x64.zip",
        "rustxcraft-launcher-windows-x64.zip",
    ),
    (
        "windows",
        "aarch64",
        "rustxcraft-windows-arm64.zip",
        "rustxcraft-launcher-windows-arm64.zip",
    ),
];
