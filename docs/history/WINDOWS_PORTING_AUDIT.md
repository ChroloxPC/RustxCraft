# Windows Porting Audit — RustxCraft × Starling → RustxCraft

**Project:** RustxCraft  
**Creator / Developer:** Chrolo  

---

## 1. Android-Specific Assumptions in Starling (Excluded / Replaced)

| Starling Component | Android Assumption | RustxCraft Windows Solution |
|---|---|---|
| `crates/horizon-client/src/preparer.rs` | Extracts APK `prepare-kit.zip`, spawns `libstarling_java.so` / `libstarling_javac.so` with `LD_LIBRARY_PATH` | Uses native `rustxcraft-prepare` crate + Windows `JAVA_HOME` / Store Launcher runtime / Mojang `windows-x64` or `windows-arm64` JRE |
| `crates/starling-account/src/java.rs` | Downloads Android-specific `AngelAuraMC` / `EclipseJRE` `.tar.xz` archives with `lzma_rs` + Unix `0o755` chmod | Uses Mojang's official `launchermeta.mojang.com` runtime files (`windows-x64` / `windows-arm64`), no Unix symlink/chmod assumptions |
| `crates/horizon-client/src/accounts.rs` | `SealedStore` calling Android Keystore JNI bridge (`crate::platform::seal/open`) | Uses Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW` via `windows-sys` / `keyring`) with 2560-byte piece chunking (`<key>`, `<key>.1`, ...) |
| `crates/horizon-client/src/import.rs` | Imports Android turnip/custom Vulkan `.zip` GPU drivers (`Kind::GpuDriver`) and Bedrock touch assets (`bedrock_touch`) | Omitted on Windows; Windows uses native DX12 / Vulkan GPU drivers via `wgpu` (`third_party/wgpu-hal` Intel/DX12 fixes) |
| `packaging/android/AndroidManifest.xml` | Intent filters for `.starling` MIME/pathPattern | Windows file handling via CLI `rustxcraft import <file>` and launcher file import / Windows Explorer integration |

---

## 2. RustxCraft Windows Capabilities Retained

- **Engine (`crates/rustxcraft-client`, `rustxcraft-server`, `rustxcraft-world`, `rustxcraft-protocol`):** Native Windows x64 and ARM64 support, DirectX 12 + Vulkan + OpenGL via patched `wgpu-hal` / `naga`, `libmimalloc-sys` pre-POPCNT MSVC fix, Windows raw input / DualSense / audio / narrator.
- **Launcher (`launcher/`):** GPUI-based desktop UI, Windows Credential Manager (`keyring` `windows-native`) chunking and `ERROR_NOT_ENOUGH_MEMORY` diagnostics, Microsoft Store Minecraft Launcher runtime path discovery (`%LOCALAPPDATA%\Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local`), Shell Link shortcut writer, HKCU per-user installer, Task Scheduler support.

---

## 3. Windows Implementation Requirements Added by RustxCraft

1. **Windows Directory Layout (`crates/rustxcraft-resources/src/windows_paths.rs`):**
   - Config & Data Root: `%APPDATA%\RustxCraft` (fallback `%USERPROFILE%\AppData\Roaming\RustxCraft`)
   - Cache & Temp Runtime Root: `%LOCALAPPDATA%\RustxCraft` (fallback `%USERPROFILE%\AppData\Local\RustxCraft`)
   - Official Minecraft Discovery: `%APPDATA%\.minecraft`, Store Launcher `runtime/`, PrismLauncher, ModrinthApp, ATLauncher, GDLauncher, Dawn Client.
   - Safe path-length / UNC long-path checks (`\\?\` awareness and component sanitization).
2. **Windows Credential Manager (`crates/rustxcraft-accounts/src/store.rs`):**
   - Target service: `dev.rustxcraft.launcher`
   - Automatic splitting across `<key>`, `<key>.1`, `<key>.2`, ... with 2500-char/byte chunk limits under Credential Manager's 2560-byte cap, stale-chunk cleanup, and `ERROR_NOT_ENOUGH_MEMORY` user guidance.
   - `accounts.json` stores public profile metadata only (Microsoft UUID/name/skin/cape + Offline profile names); zero secrets in plaintext JSON.
3. **Standalone Bootstrap & Offline Multiplayer (`rustxcraft-resources` + `rustxcraft-accounts` + `launcher`):**
   - Official Mojang bootstrap (`client.jar` + `server.jar` + libraries + natives + assets + temporary Java 25) usable without gating behind an active Microsoft login.
   - Offline profiles for single-player, LAN, and offline-mode (`online-mode=false`) servers via `--name <offline_name>` (without `--developer-single-player` lock), clearly distinguished from authenticated Microsoft `--session-file` launches.

---

## 4. Build Host Environment Audit (2026-12-13)

Inspected on host (`aarch64-linux-android` Termux environment):
- **Available:** `rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0`, `git 2.56.1`, `gh 2.105.0`, `rg 16.0.0`, `python3 3.14.10`, `openjdk 21.0.13.1`, `clang 21.1.8`, `lld`.
- **Missing on this Android host for native Windows `.exe` linking:**
  - `rustup` and `x86_64-pc-windows-msvc` / `x86_64-pc-windows-gnu` Rust target stdlibs (`$(rustc --print sysroot)/lib/rustlib/` contains only `aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android`).
  - MSVC Build Tools / Windows SDK (or `mingw-w64` / `cargo-xwin`).
  - JDK 25 (OpenJDK 21 is present; JDK 25 is needed only when running/compiling Java exporters for `26.3`).
- **Verification Strategy:** All platform-agnostic and cross-platform crates (`rustxcraft-resources`, `rustxcraft-accounts`, `rustxcraft-cli`, `rustxcraft-prepare`, etc.) compile and pass `cargo test`, `cargo clippy`, and `cargo fmt --check` directly on this host, while Windows-specific `#[cfg(target_os = "windows")]` modules (`WindowsCredentialStore`, Windows paths, `launcher` Windows modules) are structured for clean `x86_64-pc-windows-msvc` CI/Windows builds.
