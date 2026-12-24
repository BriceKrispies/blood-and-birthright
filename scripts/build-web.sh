#!/usr/bin/env bash
# Builds the browser version into dist/web. Pass "release" for the shipping build.
set -euo pipefail
cd "$(dirname "$0")/.."
profile="${1:-dev}"; dir=$([ "$profile" = dev ] && echo debug || echo "$profile")
cargo build -p bb-game --lib --target wasm32-unknown-unknown --profile "$profile"
mkdir -p dist/web
wasm-bindgen --target web --no-typescript --out-dir dist/web --out-name blood_and_birthright \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/$dir/bb_game.wasm"
cp web/* dist/web/
rm -rf dist/web/assets && cp -r assets dist/web/assets
du -sh dist/web
