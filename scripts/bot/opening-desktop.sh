#!/usr/bin/env bash
# Opening on the desktop backend against the native fixture (proves the harness, not the game).
# Usage: scripts/bot/opening-desktop.sh [--seed N]
source "$(dirname "$0")/common.sh"; build
timeout 240 "$BIN" run --scenario opening --backend desktop --app "$APP" --window-title Blood --out "$OUT" --budget-s 120 "$@"
