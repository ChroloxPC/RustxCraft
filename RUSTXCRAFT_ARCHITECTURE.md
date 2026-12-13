# RustxCraft — System Architecture

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**License:** GNU LGPL-3.0-or-later (new RustxCraft crates & RustxCraft engine/launcher base; MIT & Apache-2.0 notices preserved per `LICENSE_PROVENANCE.md`)

---

## 1. High-Level Architecture

```text
+-----------------------------------------------------------------------+
|                       RustxCraft Windows Client                       |
+-----------------------------------------------------------------------+
|  Launcher Layer (launcher/ + crates/rustxcraft-cli)                   |
|   - First-run Setup & Diagnostics                                     |
|   - Profile Switcher (Microsoft Owners + Offline Profiles)            |
|   - Mojang Bootstrap Progress, Cancel & Retry                         |
|   - Server List, Resource/Shader Packs, Mods, Worlds                  |
+-----------------------------------+-----------------------------------+
                                    |
          +-------------------------+-------------------------+
          |                                                   |
          v                                                   v
+-----------------------------+               +-----------------------------+
|  crates/rustxcraft-resources|               | crates/rustxcraft-accounts  |
|   - pins.rs (Mojang + lock) |               |  - auth.rs (MSA DeviceCode) |
|   - planner.rs (client +    |               |  - profiles.rs (MS+Offline) |
|     server + libs + assets) |               |  - store.rs (Win CredMan +  |
|   - downloader.rs (16-way   |               |    ChaCha20-Poly1305 file)  |
|     atomic .part + SHA-1)   |               |  - LaunchSession (strictly  |
|   - java_bootstrap.rs       |               |    typed MS vs Offline)     |
|   - activation.rs (rollback)|               +--------------+--------------+
|   - importer.rs (.starling) |                              |
|   - windows_paths.rs        |                              |
+--------------+--------------+                              |
               |                                             |
               v                                             |
+-----------------------------+                              |
|    crates/rustxcraft-prepare   |                              |
|   - Java 25 exporters       |                              |
|   - Schema v7 resources     |                              |
|   - Sounds/Fonts/Packs/Lang |                              |
+--------------+--------------+                              |
               |                                             |
               +----------------------+----------------------+
                                      |
             Stable Launch Contract   |  --resources <dir>
             (rustxcraft-client CLI)     |  --session-file <path> (MSA)
                                      |  OR --name <user> (Offline)
                                      v
+-----------------------------------------------------------------------+
|               RustxCraft Rust Engine (crates/rustxcraft-client)             |
|   - Rendering (wgpu: DX12 / Vulkan / OpenGL, Shader Packs)            |
|   - World Loading/Saving & Terrain Generation                         |
|   - Multiplayer Protocol (net.rs: online auth iff should_authenticate)|
|   - Native & WASM Mod Host                                            |
+-----------------------------------------------------------------------+
```

---

## 2. Stable Launcher–Engine Contract

1. **Resources Handoff:** `--resources <prepared-dir>` (validated via `rustxcraft-prepare::check` and `rustxcraft-resources::activation`).
2. **Authenticated Session Handoff (Microsoft Owners Only):**
   - Launcher verifies `entitlements/mcstore` (`game_minecraft` or `product_minecraft`), writes a single-use, age-bounded (`<= 120s`), owner-readable `session-*.json` (`{"name", "uuid", "access_token", "user_type": "msa", "xuid"}`), and passes `--session-file <path>`.
   - Engine (`rustxcraft-client-render::auth::AuthSession::load`) reads and immediately deletes the file, enabling online-mode `joinServer` authentication.
3. **Offline Profile Handoff (Single-player, LAN, & `online-mode=false` Servers):**
   - Launcher passes `--name <offline_username>` (validated `1..=16` `[A-Za-z0-9_]`) and **no** `--session-file` and **no** `--developer-single-player`.
   - Engine sets `AuthSession` to `None`, derives deterministic offline UUID (`rustxcraft_protocol::crypto::offline_uuid`), allows LAN and offline-mode servers (`LoginHello.should_authenticate == false`), and refuses online-mode servers (`should_authenticate == true`) with `rustxcraft.multiplayer.not_signed_in`.
4. **Developer Single-Player Guard:** `--developer-single-player` remains intact as an explicit lockdown flag when requested, independent of normal offline profiles.
