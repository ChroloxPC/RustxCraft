# RustxCraft — License Provenance & Clean-Room Boundary

**Project:** RustxCraft  
**Creator / Developer:** chrolo  
**Date:** 2026-12-13  

---

## 1. Upstream Sources Audited

### 1.1 Kurizon (`https://github.com/sparker2k9/Kurizon`, commit `01340c10`)
- **Workspace License Declaration:** `Cargo.toml` (`[workspace.package] license = "LGPL-3.0-or-later"`) and `launcher/Cargo.toml` (`license = "LGPL-3.0-or-later"`).
- **README Notice (`README.md`):**
  - Original Kurizon/Horizon work: GNU Lesser General Public License v3.0 or later (`LGPL-3.0-or-later`).
  - Older code merged prior to Horizon's license transition: `MIT` license.
  - Note on upstream repo state: `sparker2k9/Kurizon` at commit `01340c10` omits root `LICENSE`, `LICENSES/MIT.txt`, and `THIRD_PARTY_NOTICES.md` from the repository tree even though `README.md` links to them. RustxCraft must preserve LGPL-3.0-or-later compliance and include complete license notices.
- **Third-Party Patched Crates (`third_party/`):**
  - `third_party/wgpu-hal`: `MIT OR Apache-2.0` (`LICENSE.MIT`, `LICENSE.APACHE`)
  - `third_party/naga`: `MIT OR Apache-2.0` (`LICENSE.MIT`, `LICENSE.APACHE`)
  - `third_party/libmimalloc-sys`: `MIT` (`LICENSE.txt`, `c_src/mimalloc/v3/LICENSE`)
- **Theme Icons (`crates/kurizon-theme/icons/`):**
  - `glass/LICENSE-hugeicons.txt`
  - `pixel/LICENSE-pixelarticons.txt`
- **Other Crate-Local Notices:**
  - `crates/kurizon-client-render/src/jei_recipes/LICENSE.txt`
  - `crates/kurizon-mod-package/KURIZON_MIXINS_LICENSE`
  - `packaging/windows/DXC-NOTICE.txt`
  - `tools/lra-catalog/LICENSE`

### 1.2 Starling (`https://github.com/starling-client/starling`, commit `f7104d9e49`)
- **License (`LICENSE`):** **PolyForm Shield License 1.0.0 + Starling Additional Terms 1.0** (adapted from Sunrise Additional Terms 1.0).
  - Applies to all Starling-authored changes after commit `97dd36553a67cbd7af3038603464f7725b9efaa0`.
  - Pre-`97dd3655` Horizon base code remains under `MIT` (`LICENSES/MIT-Horizon.txt`) or third-party licenses (`THIRD_PARTY_NOTICES.md`).
  - Specific files carrying explicit MIT headers: e.g., `crates/starling-account/src/profiles.rs` (`SPDX-License-Identifier: MIT`, Copyright (c) 2026 Ludovic Marie and the Horizon contributors).
- **Compatibility Impact (`Starling Additional Terms §4`):**
  - Section 4 ("Same terms downstream") mandates that everyone receiving Starling's PolyForm-Shield-covered software receives it under PolyForm Shield + Starling Additional Terms and *"Nobody can pass it on under other terms, and putting it into a product under another licence does not change this."*
  - PolyForm Shield 1.0.0 contains a Noncompete restriction (§ Noncompete) and distribution/free-fork conditions (§3) that are **incompatible with GNU LGPL-3.0-or-later**.

---

## 2. Clean-Room Engineering Policy for RustxCraft

1. **Engine & Launcher Base (`LGPL-3.0-or-later` + `MIT`):**
   - RustxCraft builds upon `sparker2k9/Kurizon` (`LGPL-3.0-or-later` and its retained `MIT` & Apache-2.0/MIT third-party crates).
   - All original Kurizon/Horizon authorship, copyright notices, and crate-level license files (`DXC-NOTICE.txt`, `third_party/*/LICENSE*`, `kurizon-theme/icons/LICENSE-*`) are preserved unmodified.
2. **No Direct Copying of PolyForm-Shield Code:**
   - **Zero** PolyForm-Shield-licensed source files from `starling-client/starling` are copied into RustxCraft.
   - Starling's source code was inspected solely to document behavioral requirements, Mojang metadata workflows, resource formats, `.starling` archive classification rules, and offline-profile semantics.
3. **Original Clean-Room Implementations by chrolo (`LGPL-3.0-or-later`):**
   - `crates/rustxcraft-resources`: Clean-room Rust implementation of Mojang bootstrap downloads (client + server + libraries + assets + temporary Java runtime), Windows paths, atomic resource activation with rollback, and universal `.starling` / `.zip` / `.hmod` archive classification & installation.
   - `crates/rustxcraft-accounts`: Clean-room Rust implementation of Microsoft device-code authentication, Windows Credential Manager chunked secret storage, ChaCha20-Poly1305 fallback secret store, and explicit offline profiles for offline-mode / LAN servers.
   - `crates/rustxcraft-cli`: Clean-room CLI & launcher integration bridge.
4. **Proprietary Minecraft Files:**
   - RustxCraft **never** ships, commits, or redistributes Mojang/Microsoft copyrighted JARs, assets, sounds, or account tokens. All Minecraft resources are fetched locally on the user's machine from Mojang's official distribution endpoints (`piston-meta.mojang.com`, `resources.download.minecraft.net`, `launchermeta.mojang.com`) or imported from the user's own local installation.
