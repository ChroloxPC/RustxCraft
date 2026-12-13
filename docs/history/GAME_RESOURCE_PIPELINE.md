# RustxCraft — Game Resource Pipeline

**Project:** RustxCraft  
**Creator / Developer:** Chrolo  

---

## 1. End-to-End Resource Flow

```text
research-lock.json / Mojang version_manifest_v2.json
        │
        ▼
[1] Version JSON Verification (SHA-1 against Pins)
        │
        ▼
[2] Download Plan Construction
    ├── versions/<v>/<v>.jar              (client SHA-1)
    ├── versions/<v>/<v>-server.jar       (server SHA-1)
    ├── libraries/<maven-path>            (Mojang OS rules + Windows natives)
    ├── assets/log_configs/<id>           (Log4j client XML)
    ├── assets/indexes/<id>.json          (Asset index JSON)
    └── assets/objects/<ab>/<hash>        (Deduplicated asset objects)
        │
        ▼
[3] Concurrent Atomic Downloader (16 workers, SHA-1 skip, .part + sync + rename)
        │
        ▼
[4] Java 25 Runtime Resolution (Local JDK -> Store Launcher -> Mojang windows-x64/arm64 JRE)
        │
        ▼
[5] rustxcraft-prepare (Schema v7, OUTPUT_VERSION 5, Java Exporters -> Rust Assets & Tables)
        │
        ▼
[6] Atomic Resource Activation (.rustxcraft-previous backup/recovery -> active resources dir)
        │
        ▼
[7] Optional Cleanup (temporary JRE + raw Mojang cache if pruning enabled)
        │
        ▼
[8] Engine Initialization (rustxcraft-client --resources <dir>)
```

---

## 2. Official Mojang Distribution Endpoints

- **Version Manifest v2:** `https://piston-meta.mojang.com/mc/game/version_manifest_v2.json`
- **Pinned Version JSON:** `https://piston-meta.mojang.com/v1/packages/<sha1>/<version>.json`
- **Client / Server / Libraries / Indexes:** URLs directly from the verified `<version>.json`
- **Asset Objects:** `https://resources.download.minecraft.net/<hash[0..2]>/<hash>`
- **Java Runtime Index:** `https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json`

All downloaded files are verified against SHA-1 (and expected byte length where specified by Mojang metadata) before replacing destination files.

---

## 3. Prepared Resource Output Contract (`rustxcraft-prepare`)

`rustxcraft-prepare` produces `<output>` (default `.local/rustxcraft-client/<version>`):
- `rustxcraft-resources.json` (`schema: 7`, `minecraft: "26.3"`)
- `rustxcraft-prepare.json` (`output_version: 5`)
- `assets/minecraft/sounds.json` + sound objects (`rustxcraft-prepare sounds`)
- `assets/minecraft/textures/gui/title/background/panorama_{0..5}.png` + `panorama_overlay.png` (`panorama`)
- `assets/minecraft/font/unifont.zip` (`fonts`)
- Built-in resource packs (`packs`)
- Bundled language files + `assets/pack.mcmeta` (`languages`)
- Exporter-generated block, item, collision, registry, command, and worldgen data tables

After `rustxcraft-prepare` completes and `rustxcraft-prepare::check` returns zero gaps, **no Java runtime is required to play RustxCraft**.

---

## 4. Universal Archive / `.starling` Import Pipeline

`rustxcraft-resources::importer` inspects incoming `.starling`, `.zip`, `.hmod`, `.hnmod`, `.mrpack`, and `.png` files without trusting filenames or extensions:
- **Magic byte check:** PNG header -> `skins/`
- **ZIP structure check (root or single top-level directory):**
  - `rustxcraft-resources.json` or `horizon-resources.json` -> Prepared resources (`activate` atomic swap)
  - `rustxcraft-native.json` or `horizon-native.json` -> `rustxcraft-native-mods/`
  - `rustxcraft-mod.toml` or `horizon-mod.toml` -> `rustxcraft-mods/`
  - `level.dat` -> `saves/` (excluding `session.lock`)
  - `pack.mcmeta` + `data/` (no `assets/`) -> `datapacks/`
  - `pack.mcmeta` + `assets/` -> `resourcepacks/`
  - `shaders/` -> `shaderpacks/`

All ZIP entry paths are strictly sanitized (`enclosed_name()` + traversal checks) before extraction.
