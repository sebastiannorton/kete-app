# Privacy guarantees — what "offline" means for Kete, and how it is verified

Kete is an offline desktop app. This document states the guarantee in plain terms and
how each claim is checked. If a claim cannot be verified, it is not made.

## The guarantee

1. **No accounts, no cloud, no telemetry.** There is nothing to sign up to and nowhere to
   send data to.
2. **No network code is compiled into the app.** This is a compile-time guarantee, not a
   setting: the Rust dependency tree contains no HTTP/TLS client crate. Enforced by
   `scripts/check-offline.sh` (run in CI on every push): it fails the build if any of
   reqwest, hyper, ureq, attohttpc, isahc, surf, awc, tungstenite, axum, actix-web, warp,
   rocket, minreq, curl, native-tls, openssl, etc. appears in `cargo tree`. (The `http`
   crate is allowed: it is types-only and performs no I/O.)
3. **All data stays on the device.** One SQLite file in the OS app-data directory, plus
   user-chosen local folders for attachments, the invoice archive, and backups. Every
   export is a file the user owns and chooses the location of (USB, Drive folder, print).
4. **The webview is locked down.** Content Security Policy
   `default-src 'self'` (see `src-tauri/tauri.conf.json`), so the frontend can only load
   bundled assets — no remote origins. Tauri capabilities
   (`src-tauri/capabilities/default.json`) grant only `core:default`; no shell, fs, or
   network permissions are enabled.
5. **No auto-updater, no phoning home.** Updates (app and tax-data) are files the user
   downloads deliberately and installs manually (Phase 8). There is no update check.
6. **AI features are file-based and opt-in.** The Context Pack is a file you create and
   paste where you choose; the optional MCP server binds to 127.0.0.1 only, with a
   per-session token, and is off by default (Phase 9).

## How to verify

- **Dependency audit (automated):** `bash scripts/check-offline.sh` → prints
  `offline guard OK` only if no network-capable crate is in `cargo tree -e normal`.
  Also run in CI on macOS and Windows for every push.
- **Compiled-tree audit (automated):** the `phase0_foundations` test suite runs
  `cargo tree --target <platform>` for every shipped platform (macOS arm64/x64,
  Windows x64/arm64) and fails if any forbidden crate appears in the *compiled* tree.
  `Cargo.lock` alone is not used for this check because it also lists optional,
  never-enabled dependencies of dependencies (e.g. tauri's optional `reqwest`),
  which are never compiled into the app.
- **OS-level check (manual, Phase 8 acceptance):** run the app for a month of normal use
  under a network monitor (e.g. Little Snitch on macOS, GlassWire on Windows) and observe
  zero outbound connections. Phase 8's done-when requires exactly this.
- **Webview check:** inspect the served CSP in devtools; `default-src 'self'` means no
  external requests are even attempted.
- **Data location check:** everything lives under the OS app-data dir
  (`~/Library/Application Support/nz.kete.app/` on macOS,
  `%APPDATA%\nz.kete.app\` on Windows) plus folders you explicitly choose.

## What this does NOT claim

- Protection against someone with physical access to your unencrypted device. Use full-disk
  encryption (FileVault / BitLocker).
- Protection of files you export yourself — once you put a backup or Context Pack
  somewhere, its safety is that location's responsibility.
