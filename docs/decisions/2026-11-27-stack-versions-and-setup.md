# Decision log — 2026-11-27: Stack versions & setup instructions (researched online)

Versions verified against official registries on 2026-11-27. Build tooling may use the
network (crates.io, npm); the app itself must never compile in network code.

## Versions (as of 2026-11-27)

| Component | Version | Source |
|---|---|---|
| Rust toolchain | rustc/cargo **1.100.0** (stable, 2026-11-09), edition 2024 | static.rust-lang.org channel-rust-stable.toml |
| Tauri | **2.12.x** — `@tauri-apps/cli` 2.12.6, `@tauri-apps/api` 2.12.5 (release `tauri-cli-v2.12.6`, 2026-11-18) | npm / github.com/tauri-apps/tauri |
| rusqlite | **0.43.0** (2026-11-15), `bundled` feature → libsqlite3-sys 0.40.0 | crates.io |
| SQLite (bundled in rusqlite) | **3.54.1** — matches current sqlite.org release | sqlite.org / libsqlite3-sys source |
| React / react-dom | **19.3.1** | npm |
| Vite | **8.4.0** | npm |
| TypeScript | **7.0.2** (stable; native/tsgo line) | npm |
| better-sqlite3 (Node-side tooling only, not shipped) | 13.2.0 | npm |

## Setup instructions captured

- **Rust**: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable`
  → installed here as 1.100.0 (aarch64-apple-darwin). Use edition 2024 in Cargo.toml.
- **Tauri 2 app scaffold**: `npm create tauri-app@latest` (creates `src-tauri/`);
  or add to an existing Vite app: `npm i -D @tauri-apps/cli`, config `tauri.conf.json`
  with `$schema: https://schema.tauri.app/config/2`, `build.frontendDist` / `build.devUrl`,
  run with `npm run tauri dev` / `npm run tauri build`.
- **Tauri 2 security model**: no `allowlist` (v1 concept). Permissions live in
  `src-tauri/capabilities/*.json` — grant the minimum, frontend gets no system access
  by default. Set CSP via `app.security.csp` (start from `default-src 'self'`; add
  `img-src 'self' data: asset: http://asset.localhost` for local file previews).
  Docs: https://v2.tauri.app/security/capabilities/, https://v2.tauri.app/security/csp/,
  config reference https://v2.tauri.app/reference/config/.
- **Frontend scaffold**: `npm create vite@latest -- --template react-ts`
  (template still `react-ts` in create-vite; React 19 + Vite 8 + TS 7).
  Tell Vite to ignore `src-tauri/` in `server.watch.ignored`.
- **rusqlite**: `rusqlite = { version = "0.43", features = ["bundled", "chrono"] }` —
  `bundled` compiles SQLite 3.54.1 from source via `cc` (needs a C compiler; macOS CLT
  provides it). Docs: https://docs.rs/rusqlite. Migrations pattern: numbered `.sql`
  files in `db/schema/`, applied in order, tracked in a `migrations` table.
- **Offline guarantee**: add no HTTP client crate (no reqwest/ureq/hyper). Tauri itself
  adds no network capability to the Rust side; keep capabilities minimal and CSP locked.

## Environment notes (this machine)

- macOS arm64, Homebrew present, Node v26.3.0 / npm 11.16.0, sqlite3 CLI 3.51.0.
- Rust installed via rustup (above). Xcode **Command Line Tools only** — no full Xcode,
  so the Tauri GUI shell (wry/webkit) cannot compile here; Phase 0 shell builds happen
  on a machine with Xcode / in CI. Phase 1 backend is a plain Rust lib + rusqlite and is
  fully testable headless via `cargo test`.
