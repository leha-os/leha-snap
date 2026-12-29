#!/usr/bin/env bash
set -euo pipefail

APP_VERSION="1.3.1"
echo "=== LEHA Snap v${APP_VERSION} - Unix Build & Test ==="

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust toolchain not found. Install from https://rustup.rs"
  exit 1
fi

cargo test
cargo build --release
mkdir -p dist
cp target/release/leha-snap "dist/leha-snap-${APP_VERSION}-unix"
sha256sum "dist/leha-snap-${APP_VERSION}-unix" > dist/SHA256SUMS.txt
echo "Build complete: dist/leha-snap-${APP_VERSION}-unix"
