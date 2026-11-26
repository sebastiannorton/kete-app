# Kete

Offline desktop financial companion for small-operation NZ sole traders and individuals.
macOS and Windows. Your data never leaves your device.

Repo: https://github.com/sebastiannorton/kete-app

## Stack

- **Shell:** Tauri 2 (`src-tauri/`, Rust backend — no HTTP client compiled in, ever)
- **Frontend:** React + TypeScript + Vite (`src/`)
- **Data:** SQLite single file (rusqlite, bundled SQLite) + versioned tax data (`packages/tax-data-nz`)
- **Tests:** `cargo test` in `src-tauri/` (golden cases for the tax engine, acceptance tests per phase)

## Develop

```sh
npm install          # frontend deps
cd src-tauri && cargo test   # backend tests (needs Rust stable via rustup)
npm run tauri dev    # run the app (needs Xcode on macOS / MSVC on Windows)
npm run build        # typecheck + build frontend to dist/
```

**Workflow: test locally, then push.** Run the full local check before every push —
CI on GitHub is a backstop, not the test loop (Windows `cargo test` is red at the
moment; see `docs/decisions/2026-11-27-open-issue-windows-ci-cargo-test.md`):

```sh
cd src-tauri && cargo test && cd ..   # backend tests
bash scripts/check-offline.sh          # offline guarantee: no network crates compiled
npm run validate --prefix packages/tax-data-nz
npm run build                          # frontend typecheck + build
```

## Offline guarantee

No accounts, no cloud, no telemetry, no network code. Enforced at compile time —
see `docs/privacy-guarantees.md` and `scripts/check-offline.sh` (run in CI).

Spec and build roadmap: `kete-build-roadmap-&-project-structure.md` (dated copies in `docs/decisions/`).
