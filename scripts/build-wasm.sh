#!/usr/bin/env bash
# Builds packages/vault to WebAssembly for the web app, into apps/web/wasm. The wasm-bindgen command
# has to be exactly the version in Cargo.toml (`make tools`).
set -eu
cd "$(dirname "$0")/.."

# wasm-bindgen reads a section that `strip = true` would remove.
CARGO_PROFILE_RELEASE_STRIP=false cargo build --locked --release --package inkspace-vault \
  --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir apps/web/wasm --out-name vault \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/inkspace_vault.wasm"
