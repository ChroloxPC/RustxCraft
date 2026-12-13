# Contributing to RustxCraft

Thank you for helping improve **RustxCraft**!

## Branch & Pull Request Policy

- `main` is protected against force-pushes and branch deletion.
- For outside contributors: fork `ChroloxPC/RustxCraft`, work on a focused feature/fix branch, and open a Pull Request targeting `main`.
- Ensure changes pass formatting and workspace checks before submitting:
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets`
  - `cargo test -p rustxcraft-resources -p rustxcraft-accounts -p rustxcraft-cli -p rustxcraft-prepare`

## Licensing & Provenance Rules

1. **Preserve all existing upstream copyright headers and license files** (`LGPL-3.0-or-later`, `MIT`, `Apache-2.0`).
2. Original contributions to `crates/rustxcraft-resources`, `crates/rustxcraft-accounts`, `crates/rustxcraft-cli`, `site/`, and documentation are accepted under the repository **MIT License** ([LICENSE](LICENSE)).
3. Contributions modifying existing Horizon-derived engine or launcher crates follow those crates' **LGPL-3.0-or-later** terms ([LICENSES/LGPL-3.0.txt](LICENSES/LGPL-3.0.txt)).
4. **Clean-Room Rule:** Never copy source code from repositories with incompatible terms (such as PolyForm Shield) and **never** commit Mojang/Microsoft copyrighted JARs, assets, or personal account tokens.
