# RustxCraft — Implementation Roadmap

**Project:** RustxCraft  
**Creator / Developer:** chrolo  

---

## Phase 0 — Repository & Environment Audit [DONE]
- Cloned and audited `sparker2k9/Kurizon` (`01340c10`) and `starling-client/starling` (`f7104d9e49`).
- Audited toolchain (`rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0`, `openjdk 21.0.13.1`, `python 3.14.10`).
- Established license provenance (`LICENSE_PROVENANCE.md`) and Windows porting audit (`WINDOWS_PORTING_AUDIT.md`).

## Phase 1 — Starling Bootstrap Research [DONE]
- Reverse-engineered Starling's `files.rs`, `java.rs`, `preparer.rs`, `preparer_install.rs`, `import.rs`, `profiles.rs`, and `accounts.rs`.
- Documented complete metadata -> download -> prepare -> activate -> cleanup flow in `STARLING_BOOTSTRAP_RESEARCH.md` and `GAME_RESOURCE_PIPELINE.md`.

## Phase 2 — `rustxcraft-resources` Crate [IN PROGRESS]
- Implement Mojang `version_manifest_v2.json` & `research-lock.json` pin verification (`pins.rs`).
- Implement unified download planner including `client.jar`, `server.jar`, libraries, Windows natives, logging config, asset index, and assets (`planner.rs`).
- Implement parallel, resumable, SHA-1-verified atomic downloader (`downloader.rs`).
- Implement Windows Java 25 discovery, Mojang runtime acquisition, and temporary runtime pruning (`java_bootstrap.rs`).
- Implement atomic resource activation with `.rustxcraft-previous` rollback recovery (`activation.rs`).
- Implement clean-room `.starling` / `.zip` / `.hmod` / `.png` archive classifier & safe extractor (`importer.rs`).
- Implement Windows path resolver and diagnostics (`windows_paths.rs`).

## Phase 3 — `rustxcraft-accounts` Crate [NEXT]
- Implement Microsoft device-code -> XBL -> XSTS -> Minecraft Services -> `entitlements/mcstore` -> Profile authentication (`auth.rs`).
- Implement `SecretStore` with Windows Credential Manager chunked storage (`<key>`, `<key>.1`, ...), ChaCha20-Poly1305 encrypted file fallback, and memory test store (`store.rs`).
- Implement multi-profile persistence (`Microsoft` + `Offline` profiles) and strict `LaunchSession` generation (`profiles.rs`).

## Phase 4 — Unified CLI (`rustxcraft-cli`) & Launcher/Engine Integration
- Build `crates/rustxcraft-cli` (`rustxcraft` binary) providing `bootstrap`, `account`, `import`, `launch`, `diagnostics`.
- Integrate `rustxcraft-resources` and `rustxcraft-accounts` into `launcher/` (`kurizon-launcher` / RustxCraft launcher) so `prepare --download`, offline profile management, and offline-mode multiplayer launches work seamlessly.
- Verify `kurizon-client` offline-mode multiplayer launch path (`--name` without `--developer-single-player`).

## Phase 5–7 — Parity, Windows Packaging & Validation
- Verify `cargo fmt --check`, `cargo clippy`, and `cargo test` across all new and modified crates.
- Configure GitHub Actions / Windows CI check for `x86_64-pc-windows-msvc` & `aarch64-pc-windows-msvc`.
- Document observed verification results in `IMPLEMENTATION_STATUS.md` and `TESTING_REPORT.md`.
