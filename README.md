# KLMWarden Desktop

KLMWarden is a local-first desktop password manager built with Tauri 2, Svelte, and Rust.

## Project status

This repository is an early development MVP and has not undergone an independent security audit. Treat it as experimental software, use only test credentials while evaluating it, and do not rely on it to protect real accounts yet.

KLMWarden is a local-first desktop password manager built with Tauri 2, Svelte, and Rust.

## Run on Linux

Install the Tauri Linux prerequisites for your distribution, plus Node.js (20+) and Rust stable. On Debian/Ubuntu, the main native packages include `build-essential`, `curl`, `wget`, `file`, `pkg-config`, `libssl-dev`, `libxdo-dev`, `librsvg2-dev`, `patchelf`, `libwebkit2gtk-4.1-dev`, and `libayatana-appindicator3-dev`.

```bash
npm install
npm run tauri dev
```

## Implemented

- Master-password create/unlock screen; no vault entries are returned to the UI before unlock.
- Separate encrypted vault at `~/.local/share/klmwarden-desktop/vault.json`.
- Argon2id key derivation (64 MiB, 3 iterations) and XChaCha20-Poly1305 authenticated encryption.
- Random salt and nonce; authenticated format metadata; restrictive `0700` directory and `0600` vault-file permissions on Unix.
- Add, edit, delete, search, copy, and password generation.
- Local security review for short/common and reused passwords.
- CSV import for common Chrome/Bitwarden-style headers and other compatible exports; CSV export is also available.
- Configurable inactivity auto-lock, manual lock, and master-password change.

## Important limitations

This is an early, unaudited password manager. It does not yet provide browser autofill/extensions, sync, TOTP, passkeys, breach-database checks, biometric unlock, or a master-password-change workflow. CSV compatibility varies by provider and export version; check imported records before relying on them. CSV exports are **plaintext** and must be protected and deleted securely after use. Clipboard contents may remain available to other applications until cleared. The frontend's inactivity lock is best-effort, not a substitute for locking the desktop.

Your master password cannot be recovered. Back up the encrypted vault file before upgrades and keep the backup protected. Do not treat this software as audited or production-grade until it has received independent security review and testing.
