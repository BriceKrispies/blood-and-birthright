#!/usr/bin/env bash
# Harness checks of perception, touch, keys, relative motion, wheel, focus and background. Usage: scripts/bot/selftest.sh
source "$(dirname "$0")/common.sh"; build
timeout 240 "$BIN" selftest --backend phone --out "$OUT"
timeout 240 "$BIN" selftest --backend desktop --app "$APP" --window-title Blood --out "$OUT"
