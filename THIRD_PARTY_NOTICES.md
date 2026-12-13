# Third-Party Notices & Licensing

**RustxCraft** (created by **chrolo**) uses a dual-compliant licensing model:

- **Original RustxCraft Crates, CLI, Docs & Showcase Site (`LICENSE` / `LICENSES/MIT.txt`):**
  - `crates/rustxcraft-resources`, `crates/rustxcraft-accounts`, `crates/rustxcraft-cli`, `site/`, and RustxCraft project documentation authored by **chrolo** are licensed under the **MIT License**.

- **Upstream Engine & Desktop Launcher Base (`LICENSES/LGPL-3.0.txt` + `LICENSES/GPL-3.0.txt`):**
  - The core game engine (`crates/rustxcraft-client*`, `crates/rustxcraft-game`, `crates/rustxcraft-prepare`, etc.) and GPUI launcher (`launcher/`) derive from **Horizon** (founded by Ludovic Marie and built by the Horizon contributors) and remain licensed under the **GNU Lesser General Public License v3.0 or later (`LGPL-3.0-or-later`)**, with earlier pre-transition Horizon files remaining under the **MIT License** (`LICENSES/MIT.txt`).
  - Both [LICENSES/LGPL-3.0.txt](LICENSES/LGPL-3.0.txt) and [LICENSES/GPL-3.0.txt](LICENSES/GPL-3.0.txt) are included alongside the repository per LGPL v3 Section 4(b).

- **Starling Reference Credit (`https://github.com/starling-client/starling`):**
  - Starling is credited as clean-room research and architectural inspiration for Mojang resource bootstrapping, temporary Java 25 cleanup, `.starling` resource pack/mod import classification, and explicit offline-mode profile semantics.
  - Because Starling's upstream additions carry the PolyForm Shield License 1.0.0 + Starling Additional Terms 1.0 (incompatible with both MIT and LGPL-3.0-or-later), **zero PolyForm-Shield-licensed Starling files are copied or distributed in RustxCraft**. All corresponding RustxCraft features were written clean-room by **chrolo**.

## Vendored & Crate-Local Notices

| Component | License | Location |
|---|---|---|
| RustxCraft clean-room crates (`rustxcraft-resources`, `rustxcraft-accounts`, `rustxcraft-cli`), docs & `site/` | `MIT` | [LICENSE](LICENSE), [LICENSES/MIT.txt](LICENSES/MIT.txt) |
| Horizon Engine & Launcher base | `LGPL-3.0-or-later` / pre-transition `MIT` | [LICENSES/LGPL-3.0.txt](LICENSES/LGPL-3.0.txt), [LICENSES/GPL-3.0.txt](LICENSES/GPL-3.0.txt) |
| `third_party/wgpu-hal` | `MIT OR Apache-2.0` | `third_party/wgpu-hal/LICENSE.MIT`, `third_party/wgpu-hal/LICENSE.APACHE` |
| `third_party/naga` | `MIT OR Apache-2.0` | `third_party/naga/LICENSE.MIT`, `third_party/naga/LICENSE.APACHE` |
| `third_party/libmimalloc-sys` & `c_src/mimalloc/v3` | `MIT` | `third_party/libmimalloc-sys/LICENSE.txt`, `third_party/libmimalloc-sys/c_src/mimalloc/v3/LICENSE` |
| `crates/rustxcraft-mod-package` mixins notice | `MIT` (`Copyright (c) 2026 levzzz`) | `crates/rustxcraft-mod-package/HORIZON_MIXINS_LICENSE` |
| Theme icons (`glass`, `pixel`) | Hugeicons / Pixelarticons | `crates/rustxcraft-theme/icons/glass/LICENSE-hugeicons.txt`, `crates/rustxcraft-theme/icons/pixel/LICENSE-pixelarticons.txt` |
| JEI Recipes data | Crate-local notice | `crates/rustxcraft-client-render/src/jei_recipes/LICENSE.txt` |
| DirectX Shader Compiler notice (`DXC`) | Microsoft / LLVM UI-NCSA | `packaging/windows/DXC-NOTICE.txt` (fetched runtime DLL includes `DXC-LICENSE-MS.txt`, `DXC-LICENSE-LLVM.txt`) |
| `tools/lra-catalog` | WTFPL | `tools/lra-catalog/LICENSE` |
| Microsoft Account Client ID notice | — | `RUSTXCRAFT_MSA_CLIENT_ID` is user/app configuration; Mojang/Microsoft assets remain property of Mojang Synergies AB / Microsoft |
