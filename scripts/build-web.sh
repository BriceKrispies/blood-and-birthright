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
cd dist/web
stat -c %s blood_and_birthright_bg.wasm > size.json
rm -f offline.js
files=$(find . -type f -printf '%P\n' | LC_ALL=C sort)
version=$(echo "$files" | xargs -d '\n' cat | sha256sum | cut -c1-16)
list=$(printf '"%s",' ./ $files)
sed -e "s|__VERSION__|$version|" -e "s|__FILES__|[${list%,}]|" ../../web/offline.js > offline.js
cd ../..
du -sh dist/web
