# Open issue (2026-11-27): `cargo test` fails on windows-latest in CI, passes on macOS

## State

- Repo: https://github.com/sebastiannorton/kete-app (main pushed; CI runs on every push).
- CI (`/.github/workflows/ci.yml`): frontend build passes on macos-latest AND windows-latest;
  Rust backend passes fully on macos-latest (offline guard + `cargo test` 13/13 + `cargo build`);
  offline guard passes on windows-latest; **`cargo test` fails on windows-latest** (~2 min in, so
  it compiles and runs, then exits 1 — either a failing test assertion or a Windows-only compile
  error in a test target).
- Locally on macOS: `cargo test` = 13/13 pass; the per-target offline guard
  (`cargo tree --target x86_64-pc-windows-msvc` etc.) is green, so the dependency-tree
  assertions are not the failure.

## What was tried to surface the log (all blocked)

Job logs require authentication; no GitHub token is available in this environment
(gh not logged in, no keychain credential readable, no token in Vibe config/logs).
In-CI debug hacks failed because the repo's `GITHUB_TOKEN` is read-only (branch push and
commit-status POST denied); `::error::` annotations from a separate step did not surface on
the check run. An earlier run failed with 0 jobs because the workflow had a job-level
`uses: tauri-apps/tauri-action/...` (step action, not a reusable workflow) — fixed by removing
that job; release workflow returns in Phase 8.

## How to debug next time

Open the failing run in the GitHub Actions UI → "Rust backend (windows-latest)" → `cargo test`
step → read the `failures:` / `panicked at` lines. Likely suspects if it's a test (not compile):
path handling in `src-tauri/tests/*` (temp dirs, attachment paths) or the `cargo tree` subprocess
in `phase0_foundations.rs::offline_guarantee_no_network_crates_compiled_for_shipped_platforms`
(`CARGO` env var / `--target` resolution on Windows).
