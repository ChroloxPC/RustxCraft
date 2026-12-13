# Security Policy

## Reporting a Vulnerability

If you discover a security issue in RustxCraft (for example in Windows Credential Manager token handling, `--session-file` handoff permissions, archive extraction/path-traversal checks in `rustxcraft-resources`, or multiplayer protocol parsing):

1. **Do not** open a public GitHub issue with exploit details or secret tokens.
2. Use GitHub **Private Vulnerability Reporting** on `ChroloxPC/RustxCraft` (or contact `ChroloxPC` privately via GitHub).
3. Include affected crate/version/commit and reproduction steps.

## Non-Bypass & Account Safety Guarantee

- Microsoft OAuth device-code tokens are stored locally in the OS credential store (Windows Credential Manager) or owner-only encrypted fallback storage (`ChaCha20-Poly1305`) and handed off via one-shot `--session-file` read-and-delete.
- Offline profiles are strictly separated from Microsoft accounts and cannot spoof online-mode authentication.
- Mojang JARs and assets are SHA-1 verified before atomic activation.
