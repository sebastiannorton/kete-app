#!/usr/bin/env bash
# Offline guarantee: fail if any network-capable crate is COMPILED for a shipped
# platform. We check `cargo tree --target ...` per platform rather than Cargo.lock,
# because Cargo.lock also lists optional dependencies of dependencies that are never
# enabled (e.g. tauri's optional reqwest) — those are never compiled.
# The `http` crate is allowed — it is a types-only library (headers/status codes)
# with no I/O; it is pulled in by tauri/wry and performs no requests.
set -euo pipefail
cd "$(dirname "$0")/../src-tauri"

FORBIDDEN='^(reqwest|hyper|hyper-util|ureq|attohttpc|isahc|surf|awc|tungstenite|tokio-tungstenite|websocket|ws|axum|actix-web|warp|rocket|minreq|curl|native-tls|openssl|openssl-sys) '

TARGETS="aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc"

for target in $TARGETS; do
  if cargo tree -e normal --prefix none --format "{p}" --target "$target" | grep -E "$FORBIDDEN"; then
    echo "OFFLINE GUARANTEE VIOLATED: network-capable crate(s) compiled for $target (see above)" >&2
    exit 1
  fi
  echo "offline guard OK: $target"
done
echo "offline guard OK: no network-capable crates compiled for any shipped platform"
