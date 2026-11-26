# Decision (2026-11-27): testing strategy — macOS-local + CI windows runners until Phase 8; VM only for Phase 8

**Decision:** From Phases 1–7, develop and test on macOS locally, with GitHub's
`windows-latest` CI runners as the free Windows signal for everything non-GUI.
Do not set up a Windows VM before Phase 8. At Phase 8 (packaging/signing/clean-machine
verification), use a fresh Windows VM (or cheap Windows hardware) with a snapshot taken
before install.

**Why:**

- The risky code is platform-neutral Rust (tax engine, ledger, CSV, receipts, backup),
  covered by the same `cargo test` suite on both OSes — CI already runs it on
  windows-latest on every push. Frontend build/typecheck also runs there.
- The platform-specific surface before packaging is small: webview/windowing differences
  (WKWebView vs WebView2) for a simple React UI.
- This dev machine is Apple Silicon; a Windows VM means Windows 11 ARM running x64 builds
  under emulation (Parallels / UTM) — fine for smoke tests, poor as a daily loop. Setup cost
  now buys little.
- Phase 8's done-when ("clean Windows machine installs the signed app; no outbound
  connections over a month of use patterns") genuinely needs a clean Windows machine —
  a fresh VM snapshotted pre-install is ideal for that.

**Related workflow decision (same date):** test locally before pushing; push only green
commits. CI is a backstop, not the test loop. See README.

**Open item:** `cargo test` on windows-latest is currently red and undiagnosed —
see `2026-11-27-open-issue-windows-ci-cargo-test.md`. Read the Actions UI log to fix;
that job is the only Windows signal until Phase 8.
