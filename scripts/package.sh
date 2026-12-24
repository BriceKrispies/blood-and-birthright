#!/usr/bin/env bash
# Builds the shipping packages into dist/: `scripts/package.sh [linux] [windows] [web]`, all three without arguments.
set -euo pipefail
cd "$(dirname "$0")/.."
[ $# -gt 0 ] || set -- linux windows web
target="${CARGO_TARGET_DIR:-target}"
extras() { # folder, triple
  cp docs/PLAYING.md "$1/README.md"
  cp docs/ASSETS.md "$1/CREDITS.md"
  python3 scripts/notices.py "$2" > "$1/THIRD-PARTY.txt"
}
desktop() { # name, triple, executable
  local out="dist/blood-and-birthright-$1"
  cargo build --release --locked -p bb-game --bin blood-and-birthright --target "$2"
  rm -rf "$out"; mkdir -p "$out"
  cp "$target/$2/release/$3" "$out/"
  cp -r assets "$out/assets"
  extras "$out" "$2"
}
for kind in "$@"; do
  case "$kind" in
    linux)
      desktop linux x86_64-unknown-linux-gnu blood-and-birthright
      tar -C dist -czf dist/blood-and-birthright-linux.tar.gz blood-and-birthright-linux ;;
    windows)
      desktop windows x86_64-pc-windows-gnu blood-and-birthright.exe
      rm -f dist/blood-and-birthright-windows.zip
      python3 -c 'import shutil; shutil.make_archive("dist/blood-and-birthright-windows", "zip", "dist", "blood-and-birthright-windows")' ;;
    web)
      scripts/build-web.sh release
      extras dist/web wasm32-unknown-unknown
      tar -C dist -czf dist/blood-and-birthright-web.tar.gz web ;;
    *) echo "unknown package: $kind" >&2; exit 2 ;;
  esac
done
# Nothing recorded, saved or private may ship.
if find dist -path dist/web/offline.js -prune -o \( -name '*.mp4' -o -name '*.jsonl' -o -name '*.save' -o -name '*.log' \) -print | grep .; then
  echo "evidence or saves in a package" >&2; exit 1
fi
du -sh dist/*
